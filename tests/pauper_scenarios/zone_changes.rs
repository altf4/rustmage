use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::combat_spells::{play, resolve_scry};
use crate::flows::{announce_activation, tokens};
#[test]
fn targeted_spells_move_the_right_objects_and_pay_out_secondary_effects() {
    #[rustfmt::skip]
    let cases=[
("Ancient Grudge","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Aerial Predation","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,2,0,0,0,[0, 0, 0, 0, 0, 0]),
("Appetite for the Unnatural","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,2,0,0,0,[0, 0, 0, 0, 0, 0]),
("Asphyxiate","Grizzly Bears",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Aura Blast","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,1,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Clear a Path","Wall of Wood",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Contract Killing","Grizzly Bears",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,5302,2,[0, 0, 0, 0, 0, 0]),
("Crack Open","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,5302,1,[0, 0, 0, 0, 0, 0]),
("Craterize","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Stone Rain","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Volcanic Upheaval","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Crush","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Cursebreak","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,2,0,0,0,[0, 0, 0, 0, 0, 0]),
("Deconstruct","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 3, 0]),
("Defeat","Grizzly Bears",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Demystify","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Quiet Purity","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Desecration Plague","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Despoil","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,-2,0,0,[0, 0, 0, 0, 0, 0]),
("Spreading Rot","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,-2,0,0,[0, 0, 0, 0, 0, 0]),
("Dissenter's Deliverance","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Drain the Well","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,2,0,0,0,[0, 0, 0, 0, 0, 0]),
("Earth Rift","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Eyeblight's Ending","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Feast of Dreams","Spirited Companion",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Fragmentize","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Gleeful Sabotage","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Sundering Vitae","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Glissa's Scorn","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,-1,0,0,[0, 0, 0, 0, 0, 0]),
("Guiding Bolt","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,2,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Lava Flow","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Wrecking Ball","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Lay Waste","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Liturgy of Blood","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 3, 0, 0, 0]),
("Maw of the Mire","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,4,0,0,0,[0, 0, 0, 0, 0, 0]),
("Melt Terrain","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,-2,0,0,[0, 0, 0, 0, 0, 0]),
("Poison the Well","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,-2,0,0,[0, 0, 0, 0, 0, 0]),
("Molten Frame","Ornithopter",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Natural State","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Nature's Claim","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,4,0,0,[0, 0, 0, 0, 0, 0]),
("Radiant's Judgment","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Ray of Dissolution","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,3,0,0,0,[0, 0, 0, 0, 0, 0]),
("Ray of Distortion","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Ray of Revelation","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Reach of Shadows","Grizzly Bears",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Reclaiming Vines","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Rend Flesh","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Rend Spirit","Bloodghast",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Root Out","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,5296,1,[0, 0, 0, 0, 0, 0]),
("Scrap","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Seismic Spike","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 2, 0, 0]),
("Shower of Arrows","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,1,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Sip of Hemlock","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,-2,0,0,[0, 0, 0, 0, 0, 0]),
("Skywhaler's Shot","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,1,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Smash","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,1,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Strangling Soot","Grizzly Bears",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Survey the Wreckage","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,5324,1,[0, 0, 0, 0, 0, 0]),
("Swat","Grizzly Bears",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Thornado","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Turn to Dust","Bone Saw",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 1, 0]),
("Urgent Exorcism","Glorious Anthem",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Victim of Night","Shivan Dragon",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Victorious Destruction","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,-1,0,0,[0, 0, 0, 0, 0, 0]),
("Violent Impact","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Volcanic Submersion","Forest",Zone::Battlefield,Zone::Graveyard,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Dust to Dust","Bone Saw",Zone::Battlefield,Zone::Exile,false,false,2,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Structural Distortion","Bone Saw",Zone::Battlefield,Zone::Exile,false,false,1,0,0,0,0,-2,0,0,[0, 0, 0, 0, 0, 0]),
("Erase","Glorious Anthem",Zone::Battlefield,Zone::Exile,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Forsake the Worldly","Bone Saw",Zone::Battlefield,Zone::Exile,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Last Breath","Grizzly Bears",Zone::Battlefield,Zone::Exile,false,false,1,0,0,0,0,4,0,0,[0, 0, 0, 0, 0, 0]),
("Pillar of Light","Shivan Dragon",Zone::Battlefield,Zone::Exile,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Scour from Existence","Forest",Zone::Battlefield,Zone::Exile,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Shattering Blow","Bone Saw",Zone::Battlefield,Zone::Exile,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Wipe Clean","Glorious Anthem",Zone::Battlefield,Zone::Exile,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Boomerang","Forest",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Eye of Nowhere","Forest",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Regress","Forest",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Call to Heel","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,1,0,1,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Dematerialize","Forest",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Depths of Desire","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,0,5302,1,[0, 0, 0, 0, 0, 0]),
("Drag Under","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,1,1,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Repulse","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,1,1,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Symbol of Unsummoning","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,1,1,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Dramatic Rescue","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,2,0,0,0,[0, 0, 0, 0, 0, 0]),
("Floodwaters","Shivan Dragon",Zone::Battlefield,Zone::Hand,false,false,2,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Galestrike","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,true,1,1,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Hoodwink","Glorious Anthem",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Leave in the Dust","Bone Saw",Zone::Battlefield,Zone::Hand,false,false,1,1,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Narrow Escape","Forest",Zone::Battlefield,Zone::Hand,true,false,1,0,0,0,4,0,0,0,[0, 0, 0, 0, 0, 0]),
("Quicksilver Geyser","Glorious Anthem",Zone::Battlefield,Zone::Hand,false,false,2,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Rescind","Forest",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Saving Grasp","Grizzly Bears",Zone::Battlefield,Zone::Hand,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Select for Inspection","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,true,1,0,0,1,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Silent Departure","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Undo","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,2,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Vapor Snag","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,-1,0,0,[0, 0, 0, 0, 0, 0]),
("Voyage's End","Grizzly Bears",Zone::Battlefield,Zone::Hand,false,false,1,0,0,1,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Winds of Rebuke","Glorious Anthem",Zone::Battlefield,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Banishment Decree","Glorious Anthem",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Disempower","Bone Saw",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Excommunicate","Shivan Dragon",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Forced Retreat","Shivan Dragon",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Griptide","Shivan Dragon",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Repel","Shivan Dragon",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Time Ebb","Shivan Dragon",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Gone Missing","Forest",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,5296,1,[0, 0, 0, 0, 0, 0]),
("Grasp of Phantoms","Shivan Dragon",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Natural Obsolescence","Bone Saw",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Run Aground","Bone Saw",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Temporal Eddy","Shivan Dragon",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Temporal Spring","Forest",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Uproot","Forest",Zone::Battlefield,Zone::Library,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Coffin Purge","Shivan Dragon",Zone::Graveyard,Zone::Exile,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Cremate","Forest",Zone::Graveyard,Zone::Exile,false,false,1,1,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Shadowfeed","Bone Saw",Zone::Graveyard,Zone::Exile,false,false,1,0,0,0,3,0,0,0,[0, 0, 0, 0, 0, 0]),
("Vile Rebirth","Shivan Dragon",Zone::Graveyard,Zone::Exile,false,false,1,0,0,0,0,0,5258,1,[0, 0, 0, 0, 0, 0]),
("Boggart Birth Rite","Raging Goblin",Zone::Graveyard,Zone::Hand,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Death's Duet","Shivan Dragon",Zone::Graveyard,Zone::Hand,true,false,2,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Déjà Vu","Stone Rain",Zone::Graveyard,Zone::Hand,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Sage's Knowledge","Stone Rain",Zone::Graveyard,Zone::Hand,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Disturbing Plot","Grizzly Bears",Zone::Graveyard,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Mine Excavation","Bone Saw",Zone::Graveyard,Zone::Hand,false,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Morgue Theft","Grizzly Bears",Zone::Graveyard,Zone::Hand,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Reclaim","Forest",Zone::Graveyard,Zone::Library,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Salvage","Forest",Zone::Graveyard,Zone::Library,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Reconstruction","Bone Saw",Zone::Graveyard,Zone::Hand,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Ritual of Restoration","Bone Saw",Zone::Graveyard,Zone::Hand,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Revive","Grizzly Bears",Zone::Graveyard,Zone::Hand,true,false,1,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Revive the Shire","Forest",Zone::Graveyard,Zone::Hand,true,false,1,0,0,0,0,0,5246,1,[0, 0, 0, 0, 0, 0]),
("Unmake the Graves","Shivan Dragon",Zone::Graveyard,Zone::Hand,true,false,2,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Urborg Uprising","Shivan Dragon",Zone::Graveyard,Zone::Hand,true,false,2,1,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
("Wander in Death","Shivan Dragon",Zone::Graveyard,Zone::Hand,true,false,2,0,0,0,0,0,0,0,[0, 0, 0, 0, 0, 0]),
    ];
    for (
        name,
        subject,
        origin,
        dest,
        own,
        tapped,
        count,
        draw,
        their_draw,
        scry,
        life,
        other,
        token,
        amount,
        bonus,
    ) in cases
    {
        let mut g = scenario(P);
        let owner = if own { P } else { P.other() };
        let card = put(&mut g, P, name, Zone::Hand);
        let mut targets = Vec::new();
        for _ in 0..count {
            let victim = put(&mut g, owner, subject, origin);
            g.state.objects[victim as usize].tapped = tapped;
            targets.push(Target::Card(victim));
        }
        if count > 1 {
            announce(&mut g, card, &targets);
        } else {
            play(&mut g, card, targets[0]);
        }
        let mana = g.state.players[0].mana;
        resolve_scry(&mut g, scry);
        for target in targets {
            let Target::Card(victim) = target else {
                unreachable!()
            };
            assert_eq!(g.object_view(victim).zone, dest, "{name}");
            if dest == Zone::Library {
                let lib = &g.state.players[owner.index()].library;
                assert_eq!(
                    if name == "Natural Obsolescence" {
                        lib.first()
                    } else {
                        lib.last()
                    },
                    Some(&victim),
                    "{name}"
                );
            }
        }
        assert_eq!(g.state.players[0].life, 20 + life, "{name}");
        assert_eq!(g.state.players[1].life, 20 + other, "{name}");
        assert_eq!(g.state.players[0].cards_drawn_this_turn, draw, "{name}");
        assert_eq!(
            g.state.players[1].cards_drawn_this_turn, their_draw,
            "{name}"
        );
        assert_eq!(
            g.state.players[0].mana,
            std::array::from_fn(|i| mana[i] + bonus[i]),
            "{name}"
        );
        if amount > 0 {
            assert_eq!(
                tokens(&g, P, Card::from_catalogue_id(token)).len(),
                amount,
                "{name}"
            );
        }
        if name == "Winds of Rebuke" {
            for p in &g.state.players {
                assert_eq!(p.library.len(), 6);
            }
        }
        if [
            "Ancient Grudge",
            "Earth Rift",
            "Ray of Distortion",
            "Ray of Revelation",
            "Strangling Soot",
            "Dematerialize",
            "Saving Grasp",
            "Silent Departure",
            "Grasp of Phantoms",
            "Coffin Purge",
            "Morgue Theft",
        ]
        .contains(&name)
        {
            let victim = put(&mut g, owner, subject, origin);
            g.state.players[0].mana = [8; 6];
            act(&mut g, Action::AnnounceFlashback { card });
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(victim),
                },
            );
            if g.legal_actions().contains(&Action::FinishTargets) {
                act(&mut g, Action::FinishTargets);
            }
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(victim).zone, dest, "{name}");
            assert_eq!(g.object_view(card).zone, Zone::Exile, "{name}");
        }
    }
}

#[test]
fn removal_cycling_discards_the_spell_to_draw_instead() {
    for (name, payment) in [
        ("Dissenter's Deliverance", [0, 0, 0, 0, 1, 0]),
        ("Lay Waste", [0, 0, 0, 0, 0, 2]),
        ("Molten Frame", [0, 0, 0, 0, 0, 2]),
        ("Radiant's Judgment", [0, 0, 0, 0, 0, 2]),
        ("Scrap", [0, 0, 0, 0, 0, 2]),
        ("Swat", [0, 0, 0, 0, 0, 2]),
        ("Thornado", [0, 0, 0, 0, 1, 1]),
        ("Violent Impact", [0, 0, 0, 0, 0, 2]),
        ("Volcanic Submersion", [0, 0, 0, 0, 0, 2]),
        ("Forsake the Worldly", [0, 0, 0, 0, 0, 2]),
        ("Wipe Clean", [0, 0, 0, 0, 0, 3]),
        ("Floodwaters", [0, 0, 0, 0, 0, 2]),
        ("Rescind", [0, 0, 0, 0, 0, 2]),
        ("Wander in Death", [0, 0, 0, 0, 0, 2]),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Hand);
        let draw = put(&mut g, P, "Island", Zone::Library);
        g.state.players[0].mana = payment;
        announce_activation(&mut g, source, 0);
        act(&mut g, Action::PayCosts { payment });
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        settle(&mut g);
        assert_eq!(g.object_view(draw).zone, Zone::Hand, "{name}");
    }
}
#[test]
fn filtered_removal_rejects_illegal_objects_without_spending_the_spell() {
    for (name, illegal, legal) in [
        ("Victim of Night", "Bloodghast", "Shivan Dragon"),
        ("Defeat", "Shivan Dragon", "Grizzly Bears"),
        ("Aerial Predation", "Grizzly Bears", "Shivan Dragon"),
        ("Crush", "Ornithopter", "Bone Saw"),
        ("Galestrike", "Shivan Dragon", "Grizzly Bears"),
        ("Natural State", "Shivan Dragon", "Bone Saw"),
        ("Eyeblight's Ending", "Llanowar Elves", "Grizzly Bears"),
        ("Molten Frame", "Bone Saw", "Ornithopter"),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let no = put(&mut g, P.other(), illegal, Zone::Battlefield);
        let yes = put(&mut g, P.other(), legal, Zone::Battlefield);
        if name == "Galestrike" {
            g.state.objects[yes as usize].tapped = true;
        }
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(no),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(yes),
            },
        );
    }
}
