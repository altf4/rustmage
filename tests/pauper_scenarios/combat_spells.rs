use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

// Opt into the printed mana payment and decline any optional conspire cost.
pub(super) fn play(g: &mut Game, card: CardId, target: Target) {
    let printed = g.object_view(card).card;
    if printed.info().mana_cost.contains('/') || printed.has_conspire() {
        act(g, Action::AnnounceCast { card });
        if printed.info().mana_cost.contains('/') {
            let choices = g.observe(P).cost_choices;
            let cost = choices
                .iter()
                .find(|c| c.phyrexian_life.unwrap_or(0) == 0 && c.cost.colored == printed.cost().0)
                .unwrap()
                .index;
            act(g, Action::ChooseSpellCost { cost });
        }
        if printed.has_conspire() {
            act(g, Action::ChooseConspire { pay: false });
        }
        act(g, Action::ChooseTarget { target });
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(g, Action::FinishTargets);
        }
        pay(g);
    } else {
        cast(g, card, Some(target));
    }
}
pub(super) fn resolve_scry(g: &mut Game, count: usize) {
    if count > 0 {
        act(g, Action::Pass);
        act(g, Action::Pass);
        let choice = g.observe(P).library_choice.unwrap();
        assert!(!choice.surveil);
        assert_eq!(choice.remaining.len(), count);
        assert!(g.observe(P.other()).library_choice.is_none());
        for _ in 0..count {
            choose(g, |a| {
                matches!(
                    a,
                    Action::ArrangeLibrary {
                        destination: LibraryDestination::Top,
                        ..
                    }
                )
            });
        }
    }
    settle(g);
}

#[derive(Clone, Copy)]
enum Secondary {
    Plain,
    Untap,
    Tap,
    Draw,
    Scry(usize),
    Own,
}

#[test]
fn targeted_changes_expire_and_respect_secondary_effects() {
    use Secondary::*;
    #[rustfmt::skip]
    let cases = [
        ("Mutagenic Growth", (2,2), Keywords::NONE, Plain),
        ("Afflict", (-1,-1), Keywords::NONE, Draw),
        ("Aim High", (2,2), Keywords::REACH, Untap),
        ("Angelic Blessing", (3,3), Keywords::FLYING, Plain),
        ("Armor of Shadows", (1,0), Keywords::INDESTRUCTIBLE, Plain),
        ("Auger Spree", (4,-4), Keywords::NONE, Plain),
        ("Barkshell Blessing", (2,2), Keywords::NONE, Plain),
        ("Battlewise Valor", (2,2), Keywords::NONE, Scry(1)),
        ("Bewilder", (-3,0), Keywords::NONE, Draw),
        ("Brute Strength", (3,1), Keywords::TRAMPLE, Plain),
        ("Bull Rush", (2,0), Keywords::NONE, Plain),
        ("Coat with Venom", (1,2), Keywords::DEATHTOUCH, Plain),
        ("Colossal Might", (4,2), Keywords::TRAMPLE, Plain),
        ("Crowd's Favor", (1,0), Keywords::FIRST_STRIKE, Plain),
        ("Cruel Finality", (-2,-2), Keywords::NONE, Scry(1)),
        ("Demon's Grasp", (-5,-5), Keywords::NONE, Plain),
        ("Disorient", (-7,0), Keywords::NONE, Plain),
        ("Fatal Fumes", (-4,-2), Keywords::NONE, Plain),
        ("Ferocious Charge", (4,4), Keywords::NONE, Scry(2)),
        ("Fists of the Anvil", (4,0), Keywords::NONE, Plain),
        ("Fit of Rage", (3,3), Keywords::FIRST_STRIKE, Plain),
        ("Flowstone Strike", (1,-1), Keywords::HASTE, Plain),
        ("Gather Courage", (2,2), Keywords::NONE, Plain),
        ("Gerrard's Command", (3,3), Keywords::NONE, Untap),
        ("Grotesque Mutation", (3,1), Keywords::LIFELINK, Plain),
        ("Howling Fury", (4,0), Keywords::NONE, Plain),
        ("Hydrosurge", (-5,0), Keywords::NONE, Plain),
        ("Lose Hope", (-1,-1), Keywords::NONE, Scry(2)),
        ("Lost in a Labyrinth", (-3,0), Keywords::NONE, Scry(1)),
        ("Mortal's Ardor", (1,1), Keywords::LIFELINK, Plain),
        ("Mortal's Resolve", (1,1), Keywords::INDESTRUCTIBLE, Plain),
        ("Ornamental Courage", (1,3), Keywords::NONE, Untap),
        ("Phytoburst", (5,5), Keywords::NONE, Plain),
        ("Pull Under", (-5,-5), Keywords::NONE, Plain),
        ("Qilin's Blessing", (2,2), Keywords::NONE, Plain),
        ("Rise to the Challenge", (2,0), Keywords::FIRST_STRIKE, Plain),
        ("Rush of Adrenaline", (2,1), Keywords::TRAMPLE, Plain),
        ("Rush of Vitality", (1,0), Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE), Plain),
        ("Savage Surge", (2,2), Keywords::NONE, Untap),
        ("Screaming Fury", (5,0), Keywords::HASTE, Plain),
        ("Seize the Initiative", (1,1), Keywords::FIRST_STRIKE, Plain),
        ("Shape the Sands", (0,5), Keywords::REACH, Plain),
        ("Shrink", (-5,0), Keywords::NONE, Plain),
        ("Silk Net", (1,1), Keywords::REACH, Plain),
        ("Skillful Lunge", (2,0), Keywords::FIRST_STRIKE, Plain),
        ("Snare the Skies", (1,1), Keywords::REACH, Plain),
        ("Spidery Grasp", (2,4), Keywords::REACH, Untap),
        ("Stabbing Pain", (-1,-1), Keywords::NONE, Tap),
        ("Stand Firm", (1,1), Keywords::NONE, Scry(2)),
        ("Sudden Strength", (3,3), Keywords::NONE, Draw),
        ("Tar Snare", (-3,-2), Keywords::NONE, Plain),
        ("Thunder Strike", (2,0), Keywords::FIRST_STRIKE, Plain),
        ("Titan's Strength", (3,1), Keywords::NONE, Scry(1)),
        ("Uncanny Speed", (3,0), Keywords::HASTE, Plain),
        ("Unnatural Predation", (1,1), Keywords::TRAMPLE, Plain),
        ("Veteran's Reflexes", (1,1), Keywords::NONE, Untap),
        ("Vines of the Recluse", (1,2), Keywords::REACH, Untap),
        ("Woodcutter's Grit", (3,3), Keywords::HEXPROOF, Own),
        ("Wring Flesh", (-3,-1), Keywords::NONE, Plain),
        ("Accelerate", (0,0), Keywords::HASTE, Draw),
        ("Assault Strobe", (0,0), Keywords::DOUBLE_STRIKE, Plain),
        ("Cloak of Feathers", (0,0), Keywords::FLYING, Draw),
        ("Double Cleave", (0,0), Keywords::DOUBLE_STRIKE, Plain),
        ("Ephemeral Shields", (0,0), Keywords::INDESTRUCTIBLE, Plain),
        ("Expedite", (0,0), Keywords::HASTE, Draw),
        ("Jump", (0,0), Keywords::FLYING, Plain),
        ("Leap", (0,0), Keywords::FLYING, Draw),
        ("Serpent's Gift", (0,0), Keywords::DEATHTOUCH, Plain),
        ("Ticked Off", (0,0), Keywords::DOUBLE_STRIKE, Plain),
        ("Unnatural Speed", (0,0), Keywords::HASTE, Plain),
        ("Vault Skyward", (0,0), Keywords::FLYING, Untap),
        ("Withstand Death", (0,0), Keywords::INDESTRUCTIBLE, Plain),

    ];
    for (name, (power, toughness), keywords, effect) in cases {
        let mut g = scenario(P);
        let owner = if matches!(effect, Own) { P } else { P.other() };
        let id = put(&mut g, owner, "Colossal Dreadmaw", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let before = g.keywords(id);
        g.state.objects[id as usize].tapped = matches!(effect, Untap);
        play(&mut g, card, Target::Card(id));
        resolve_scry(&mut g, if let Scry(n) = effect { n } else { 0 });
        assert_eq!(stats(&g, id), (6 + power, 6 + toughness), "{name}");
        assert_eq!(g.keywords(id), before.union(keywords), "{name}");
        assert_eq!(g.object_view(id).tapped, matches!(effect, Tap), "{name}");
        assert_eq!(
            g.state.players[P.index()].cards_drawn_this_turn,
            if matches!(effect, Draw) { 1 } else { 0 },
            "{name}"
        );
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, id), (6, 6), "{name}");
        assert_eq!(g.keywords(id), before, "{name}");
    }
}

#[test]
fn mass_bonuses_are_frozen_to_the_correct_side() {
    let cases = [
        ("Banners Raised", (1, 0), (0, 0)),
        ("Bar the Door", (0, 4), (0, 0)),
        ("Chorus of Woe", (1, 0), (0, 0)),
        ("Righteous Charge", (2, 2), (0, 0)),
        ("Scare Tactics", (1, 0), (0, 0)),
        ("Shield Wall", (0, 2), (0, 0)),
        ("Solidarity", (0, 5), (0, 0)),
        ("Steadfastness", (0, 3), (0, 0)),
        ("Hell Swarm", (-1, 0), (-1, 0)),
        ("Magnify", (1, 1), (1, 1)),
        ("Marsh Gas", (-2, 0), (-2, 0)),
        ("Nausea", (-1, -1), (-1, -1)),
        ("Shrivel", (-1, -1), (-1, -1)),
        ("Drown in Sorrow", (-2, -2), (-2, -2)),
        ("Cower in Fear", (0, 0), (-1, -1)),
        ("Hysterical Blindness", (0, 0), (-4, 0)),
        ("Arms of Hadar", (0, 0), (-2, -2)),
    ];
    for (name, (ap, at), (bp, bt)) in cases {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let b = put(&mut g, P.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, P, name, Zone::Hand);
        cast(
            &mut g,
            spell,
            (name == "Arms of Hadar").then_some(Target::Player(P.other())),
        );
        resolve_scry(&mut g, usize::from(name == "Drown in Sorrow"));
        assert_eq!(stats(&g, a), (3 + ap, 3 + at), "{name}");
        assert_eq!(stats(&g, b), (3 + bp, 3 + bt), "{name}");
        let late = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        assert_eq!(stats(&g, late), (3, 3), "{name}");
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, a), (3, 3), "{name}");
        assert_eq!(stats(&g, b), (3, 3), "{name}");
    }
}
