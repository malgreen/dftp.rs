# this script approximates the total number of bytes transferred per receiver
# and the amount of overhead bytes transferred per receiver for a dftp/dget transmission

B_chunk = 16128

B_file = 35065662

N_senders = 1
N_receivers = 1
N_chunks = B_file // B_chunk

B_FileHashTree = 32736  # an approximation

B_FileReceiverRequest = (
    32
    + 32
    + 1
    + 2
    + 1
    + (N_senders * 16)
    + 1
    + (N_receivers * 16)
    + 1
    + 26
    + 8
    + 2
    + B_FileHashTree
)
B_FileReceiverResponse = 32
B_FileSenderRequest = 32 + 32 + 1 + 2 + 1 + (N_senders * 16) + 1 + (N_receivers * 16)
B_FileSenderResponse = 32
B_ChunkTransferRequest = 32 + 2 + (N_chunks * 8)
B_ChunkTransferResponse = 32 + 8 + 2 + B_chunk


B_T = (
    N_senders * (B_FileSenderRequest + B_FileSenderResponse)
    + N_receivers * (B_FileReceiverRequest + B_FileReceiverResponse)
    + N_receivers * B_ChunkTransferRequest
    + N_receivers * (N_chunks * B_ChunkTransferResponse)
)


print("total per receiver: " + str(B_T // N_receivers) + " bytes")
print("overhead per receiver: " + str((B_T // N_receivers) - B_file) + " bytes")
