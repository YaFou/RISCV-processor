# Slideshow

## Objectif

Présenter l'entièreté du projet, du fonctionnement du FPGA au processeur RISC-V.

## Plan

0. Présentation du projet
    - Nom (Fabriquer un processeur RISC-V)
    - Membres du groupe
    - Plan de la présentation

1. Présentation de la carte FPGA
    - Puce FPGA/HPS
    - Écrans 7-segments, LEDs, boutons, interrupteurs
    - Port VGA
    - [SDRAM]
    - [Connecteurs GPIO]
    - [Port PS2]

2. Langage de description matérielle et fonctionnement du tissu FPGA
    - Histoire de SystemVerilog
    - Présentation de ModelSim (simulateur de SystemVerilog)
    - Présentation de Quartus (synthétiseur de SystemVerilog)
    - Exemple de synthèse d'un module simple sur le FPGA

3. Présentation du RISC-V et schémas logiques
    - Esprit et histoire de l'architecture: ensemble d'instructions simplifié
    - Explications des différents blocs
    - Exemple de traitement d'un instruction

4. Introduction au pipeline
    - Esprit du pipeline
    - Exemple d'execution d'instruction successives
    - Dépendances de données et de contrôle

5. Présentation des périphériques et du MMIO
    - Principe: utiliser de périphériques
    - RAM
    - GPIO
    - Tampon image et VGA
    - [SDRAM]

6. Vers du langage machine
    - Assembleur RISC-V
    - Rust

7. Démonstration super cool ?
