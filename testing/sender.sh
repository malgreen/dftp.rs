#!/bin/bash

echo "register add"
dget register add -p nasa_artemis_2_liftoff.mp4

echo "register ls"
dget register ls

echo "service run"
dget service run
