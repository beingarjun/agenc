#include <stdio.h>
#include <math.h>
#include <stdbool.h>

typedef double num;

static inline void agen_print(num x){ if (fabs(x - (long long)x) < 1e-9) printf("%lld\n", (long long)x); else printf("%g\n", x); }

static num planner(num a0, num a1){
    {
        if (((a1) < (a0))) {
            return 1;
        }
        return 0;
    }
}

static num worker(num a0, num a1){
    {
        if (((a1) > (0))) {
            {
                return ((a1) - (1));
            }
        }
        return a1;
    }
}

static num monitor(num a0, num a1, num a2){
    {
        (agen_print(((1000) + (a0))), 0);
        (agen_print(((2000) + (a1))), 0);
        (agen_print(((3000) + (a2))), 0);
        return 0;
    }
}

int main(){
    {
        num backlog = 0;
        num next_task = 1;
        num goal = 3;
        num step = 0;
        num max_steps = 20;
        while (((step) < (max_steps))) {
            {
                num created = planner(goal, backlog);
                if (((created) == (1))) {
                    {
                        backlog = ((backlog) + (1));
                        (agen_print(next_task), 0);
                        next_task = ((next_task) + (1));
                    }
                }
                if (((backlog) > (0))) {
                    {
                        backlog = worker(((next_task) - (1)), backlog);
                        (agen_print(((4000) + (((next_task) - (1))))), 0);
                    }
                }
                monitor(step, next_task, backlog);
                step = ((step) + (1));
            }
        }
        (agen_print(((9000) + (step))), 0);
    }
return 0;}
