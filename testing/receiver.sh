#!/bin/bash

rm nasa_artemis_2_liftoff.mp4

echo "register ls";
dget register ls

# script arguments are passed on to `dget transfer`
echo "transfer"
dget transfer "$@"

echo "service run"
dget service run
