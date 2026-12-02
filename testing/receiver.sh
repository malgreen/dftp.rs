#!/bin/bash

rm nasa_artemis_2_liftoff.mp4

echo "register ls";
dget register ls

# script arguments are passed on to `dget transfer`
if [ "$#" -gt 0 ]; then
    echo "transfer"
    dget transfer "$@"
fi

echo "service run"
dget service run
