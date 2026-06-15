#include <dlfcn.h>
#include <iostream>
#include <ostream>

class Add {
public:
  virtual int add() = 0;
};

class Adder : Add {
  int a;
  int b;

public:
  Adder() {}
  int add() override { return a + b; }
};

int main() {

  /* based on this operation working
  Add *add = (Add *)new Adder();

  std::cout << "add->add(2, 3) = " << add->add(2, 3) << std::endl;

  void **vtable = *reinterpret_cast<void ***>(add);

  int (*addfunc)(Add *, int, int) = (int (*)(Add *, int, int))vtable[0];

  std::cout << "addfunc(2, 3) = " << addfunc(add, 2, 3) << std::endl;
  */

  void *lib_handle;
  void *(*fetch_virtual)();

  lib_handle = dlopen("./libtest.so", RTLD_LAZY);
  if (!lib_handle) {
    fputs(dlerror(), stderr);
    exit(1);
  }
  fetch_virtual = (void *(*)())dlsym(lib_handle, "fetch_virtual");

  Add *adder = (Add *)fetch_virtual();

  void **vtable = *reinterpret_cast<void ***>(adder);
  int (*addfunc)(Adder *) = (int (*)(Adder *))vtable[0];
  std::cout << "addfunc(2, 3) = " << addfunc((Adder *)adder) << std::endl;

  int val = adder->add();
  std::cout << "adder->add(3, 2) = " << val << std::endl;

  dlclose(lib_handle);
}
