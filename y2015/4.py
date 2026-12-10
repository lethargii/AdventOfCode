import hashlib

def md5(string, nb_zeros):
    i = 1
    while True:
        h = hashlib.md5()
        h.update((string + str(i)).encode('ASCII'))
        if(h.hexdigest()[0:5] == "0" * nb_zeros):
            return i
        i += 1

if __name__ == "__main__":
    #print(md5("ckczppom", 5))
    print(md5("ckczppom", 6))
