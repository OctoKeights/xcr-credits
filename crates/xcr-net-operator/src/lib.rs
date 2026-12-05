// ============================================================================================== //
//                          ..::-----::..                                                         //
//                    ..::--=============--::..                     CREDITS (XCR)                 //
//              ..::--=========================--::..               ----------------------------- //
//        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  //
//  ..::--==================-------------==================--::..                                 //
// :==================-------------------------==================:  INTEGRITY                     //
// :==============---------------------------------==============:  INNOVATION                    //
// :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           //
// :=========--------###---------------------###--------=========:                                //
// :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      //
// :=========--------#####-----------------#####--------=========:  Apache-2.0                    //
// :=================#####=================#####=================:  Copyright (c) 2026 Credits    //
// :---------======###############################======---------:                                //
// :---------======###############################======---------:  ----------------------------- //
// :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci //
// :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy //
//  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe //
//  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs //
//  :----------=============######+######=============----------:   xgdo xgfu                     //
//   :----------=============###########=============----------:    ----------------------------- //
//    :----------=============#########=============----------:                                   //
//     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  //
//      :-----------============#####============-----------:                                     //
//        :-----------===========###===========-----------:                                       //
//         :------------==========#==========------------:                                        //
//           :-------------===============-------------:                                          //
//             ::---------------=====---------------::                                            //
//                ::-------------------------------::                                             //
//                   ::-------------------------::                                                //
//                       :::---------------:::                                                    //
//                            :::::::::::                                                         //
// ============================================================================================== //

//! The network operator (`xcr-net-operator`): the rate regulator for the life of the network.
//!
//! From a seal it sets the next epoch's difficulty, judges that seal, and computes what it pays,
//! including the emission schedule, the halvings and the issuance cap. It checks a chain of seals
//! for a node catching up, and it checks that a new binary still follows the same money rules.
//! This crate is part of the rules layer (`docs/UPGRADES.md` §10): every node must get the same
//! answer, or the committee cannot agree. A change to what it returns is a network upgrade. It is
//! sealed like `xcr-contracts`: it reads no file, socket, clock or random generator. The node
//! engine (`xcr-node-engine`) passes in the clock and what the node has seen, and applies the answer.

#![forbid(unsafe_code)]

pub mod constitution;
pub mod epoch;
pub mod money;
pub mod seal;
pub mod seal_chain;
pub mod seal_shares;

mod release_probe;
mod seal_chain_tests;

pub use release_probe::release_probe;
