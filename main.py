import sounddevice as sd
import numpy as np
import pandas as pd
from scipy.io.wavfile import write
from datetime import datetime
DURATION = 300  # seconds
FS = 8000  # Sample rate
CHANNELS = 1  # Mono
DATATYPE = "float32"  # Data type
TIME = datetime.now().strftime("%Y-%m-%d_%H-%M-%S")


def calculate_decibels():   
    print("Recording...")
    recording = sd.rec(int(DURATION * FS), samplerate=FS, channels=CHANNELS,dtype=DATATYPE)
    sd.wait()  
    print("Recording complete.")
    print("Saving recording...")
    write(f'recordings\{TIME}.wav', FS, recording) 
    print(f"Recording saved as {TIME}.wav")

    rms_8khz = np.sqrt(np.mean(recording**2))
    if rms_8khz <= 0:
        rms_guvenli = 1e-10
    else:
        rms_guvenli = rms_8khz

    decibel_8khz = 20 * np.log10(rms_guvenli / 1.0)
    print(f"Decibel Level (8kHz): {decibel_8khz} dB")

    return decibel_8khz

def import_to_csv(decibel_level):
    data = pd.DataFrame(data=[[f"{TIME}",decibel_level]], columns=[["TIME","Decibel Level"]])
    print(data)
    data.to_csv("decibel_records.csv", mode='a+',header=not pd.io.common.file_exists("decibel_records.csv"), index=False)
    print("Decibel level saved to decibel_records.csv")

if __name__ == "__main__":
    while datetime.now().strftime("%Y-%m-%d_%H-%M-%S") < "2025-12-9_13-00-00":
        TIME = datetime.now().strftime("%Y-%m-%d_%H-%M-%S")
        decibel_level = calculate_decibels()
        import_to_csv(decibel_level)
        # print(pd.read_csv("decibel_records.csv"))
