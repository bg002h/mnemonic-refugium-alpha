#!/bin/bash
cd /scratch/code/shibboleth/mr-w14s2-r1s2-scratch
cat results/lane*-b234.out results/lane*-b67.out 2>/dev/null | grep -v "^     \[" | sed -e "s/mr-codec::[a-z0-9]* //g" -e "s/w14s2_plan_//g" | paste - - | sed -e 's/pub: rc=//' -e 's/lib: rc=//' | awk -F'\t' '{print $1 " | " $2}' | sed -e 's/compile_error=False //' | cut -c1-250
