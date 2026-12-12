@echo off
setlocal
set "NOVA_PROFILE=1"
echo GPU timing is on for this launcher session. Performance numbers include profiling overhead.
echo After exiting the game look in logs for nova-gpu-*.txt
call "%~dp0launcher.cmd"
endlocal
