//! Project the observer's words only. Event source colors are facts about the
//! spell or permanent, including across damage and life replacements.
use crate::{
    dgm_text_engine::{change, rules},
    flows,
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn replace(g: &mut Game, source: CardId, from: ChoiceColor, to: ChoiceColor) {
    change(g, source);
    branch(g, Action::ReplaceColorWord { from, to });
}

#[test]
fn a_tokens_changed_color_outlasts_the_haste_granted_at_creation() {
    let _rules = rules();
    let mut g = scenario(P);
    let ovika = put(&mut g, P, "Ovika, Enigma Goliath", Battlefield);
    let edit = put(&mut g, P, "Shock", Hand);
    cast(&mut g, edit, Some(Target::Card(ovika)));
    passes(&mut g);
    let goblin = Card::from_catalogue_id(5343);
    let old = flows::tokens(&g, P, goblin);
    assert_eq!(old.len(), 1);
    passes(&mut g);
    branch(
        &mut g,
        Action::ReplaceColorWord {
            from: ChoiceColor::Red,
            to: ChoiceColor::Green,
        },
    );
    let gain = put(&mut g, P, "Revitalize", Hand);
    cast(&mut g, gain, None);
    settle(&mut g);
    let ids = flows::tokens(&g, P, goblin);
    assert_eq!(ids.len(), 3);
    for &id in &ids {
        assert!(g.keywords(id).contains(Keywords::HASTE));
    }
    g.state.step = Step::Cleanup;
    g.finish_cleanup();
    for id in ids {
        assert_eq!(
            g.object_view(id).colors,
            if old.contains(&id) {
                colors::RED
            } else {
                colors::GREEN
            }
        );
        assert!(!g.keywords(id).contains(Keywords::HASTE));
    }
}

#[test]
fn replacement_tokens_use_the_replacing_permanents_words_and_remain_that_color() {
    let _rules = rules();
    for (provider, word, maker, token, count, power) in [
        (
            "Divine Visitation",
            ChoiceColor::White,
            "Sworn Companions",
            5569,
            2,
            4,
        ),
        (
            "Draconic Visitor",
            ChoiceColor::Red,
            "Novice Inspector",
            5288,
            1,
            5,
        ),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, provider, Battlefield);
        replace(&mut g, source, word, ChoiceColor::Blue);
        let spell = put(&mut g, P, maker, Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        let tokens = flows::tokens(&g, P, Card::from_catalogue_id(token));
        assert_eq!(tokens.len(), count, "{provider}");
        g.move_object(source, Graveyard);
        for id in tokens {
            assert_eq!(g.object_view(id).colors, colors::BLUE, "{provider}");
            assert_eq!(stats(&g, id), (power, power));
            assert!(g.keywords(id).contains(Keywords::FLYING));
        }
    }
}

#[test]
fn a_delayed_copy_uses_the_changed_color_at_mana_production_even_after_departure() {
    let _rules = rules();
    let mut g = scenario(P);
    let goggles = put(&mut g, P, "Pyromancer's Goggles", Battlefield);
    replace(&mut g, goggles, ChoiceColor::Red, ChoiceColor::White);
    g.state.players[0].mana = [0; 6];
    choose(
        &mut g,
        |a| matches!(a, Action::AnnounceMana {card,..} if *card == goggles),
    );
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 1, 0, 0]);
    g.move_object(goggles, Graveyard);
    let mut red = g.clone();
    let axe = put(&mut red, P, "Lava Axe", Hand);
    red.state.players[0].mana[5] = 4;
    cast(&mut red, axe, Some(Target::Player(Q)));
    assert_eq!(red.state.stack.len(), 1);
    settle(&mut red);
    assert_eq!(red.state.players[1].life, 15);
    let gain = put(&mut g, P, "Revitalize", Hand);
    g.state.players[0].mana[0] = 1;
    cast(&mut g, gain, None);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 26);
}

#[test]
fn changing_the_warp_grant_does_not_change_the_mana_symbol_or_the_artifact_clause() {
    let _rules = rules();
    let mut g = scenario(P);
    let source = put(&mut g, P, "Tannuk, Steadfast Second", Battlefield);
    let red = put(&mut g, P, "Kavaron Skywarden", Hand);
    let artifact = put(&mut g, P, "Goldvein Pick", Hand);
    let green = put(&mut g, P, "Grizzly Bears", Hand);
    replace(&mut g, source, ChoiceColor::Red, ChoiceColor::Green);
    let route = |card| Action::AnnounceGrantedWarp {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
        cost: ManaCost::with_symbols(2, &[ChoiceColor::Red]),
    };
    g.state.players[0].mana = [0, 0, 0, 0, 1, 2];
    reject(&mut g, route(green));
    g.state.players[0].mana = [0, 0, 0, 1, 0, 2];
    reject(&mut g, route(red));
    assert!(g.legal_actions().contains(&route(artifact)));
    branch(&mut g, route(green));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(green).zone, Battlefield);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

#[test]
fn overlapping_free_spell_permissions_expire_only_for_the_matching_colors() {
    let _rules = rules();
    let mut g = scenario(P);
    let one = put(&mut g, P, "Goblin Piker", Battlefield);
    let two = put(&mut g, P, "Goblin Piker", Battlefield);
    let blue = put(&mut g, P, "Wind Drake", Hand);
    let red = put(&mut g, P, "Goblin Piker", Hand);
    let green = put(&mut g, P, "Grizzly Bears", Hand);
    let free = |card| Action::AnnounceFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    replace(&mut g, one, ChoiceColor::Red, ChoiceColor::Blue);
    for source in [one, two] {
        flows::announce_activation(&mut g, source, 2);
        crate::pay_if_pending(&mut g);
        g.move_object(source, Graveyard);
        settle(&mut g);
        if source == one {
            reject(&mut g, free(red));
        }
    }
    g.state.players[0].mana = [0; 6];
    let mut overlap = g.clone();
    branch(&mut overlap, free(green));
    pay(&mut overlap);
    settle(&mut overlap);
    reject(&mut overlap, free(blue));
    reject(&mut overlap, free(red));
    branch(&mut g, free(blue));
    pay(&mut g);
    settle(&mut g);
    assert!(g.legal_actions().contains(&free(green)));
    branch(&mut g, free(red));
    pay(&mut g);
    settle(&mut g);
    reject(&mut g, free(green));
}

#[test]
fn a_changed_blocker_restriction_accepts_the_new_color_and_still_accepts_artifacts() {
    let _rules = rules();
    let mut g = scenario(P);
    let mage = put(&mut g, P, "Firefright Mage", Battlefield);
    let attacker = put(&mut g, P, "Grizzly Bears", Battlefield);
    let red = put(&mut g, Q, "Goblin Piker", Battlefield);
    let green = put(&mut g, Q, "Bear Cub", Battlefield);
    let artifact = put(&mut g, Q, "Ornithopter", Battlefield);
    let discard = put(&mut g, P, "Island", Hand);
    replace(&mut g, mage, ChoiceColor::Red, ChoiceColor::Green);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 1];
    flows::announce_activation(&mut g, mage, 0);
    flows::choose_targets(&mut g, &[Target::Card(attacker)]);
    let object = g.object_ref(discard);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(discard).zone, Graveyard);
    flows::attack(&mut g, attacker);
    flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: red,
        },
    );
    for blocker in [green, artifact] {
        branch(&mut g, Action::Block { attacker, blocker });
    }
}

#[test]
fn spell_lifelink_and_direct_life_gain_use_the_current_word_of_the_observer() {
    let _rules = rules();
    let mut g = scenario(P);
    let observer = put(&mut g, P, "Firesong and Sunspeaker", Battlefield);
    replace(&mut g, observer, ChoiceColor::White, ChoiceColor::Red);
    let gain = put(&mut g, P, "Revitalize", Hand);
    cast(&mut g, gain, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);
    let red = put(&mut g, P, "Lava Axe", Hand);
    cast(&mut g, red, Some(Target::Player(Q)));
    passes(&mut g);
    assert_eq!(g.state.players[0].life, 28);
    assert_eq!(g.state.pending, Pending::Targets { player: P });
    aim(&mut g, Target::Player(Q));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 12);
}

#[test]
fn a_color_damage_bonus_changes_its_matching_sources_without_recoloring_the_spells() {
    let _rules = rules();
    for (provider, bonus) in [("Torbran, Thane of Red Fell", 2), ("Mechanized Warfare", 1)] {
        let mut g = scenario(P);
        let observer = put(&mut g, P, provider, Battlefield);
        replace(&mut g, observer, ChoiceColor::Red, ChoiceColor::Black);
        let red = put(&mut g, P, "Lava Axe", Hand);
        cast(&mut g, red, Some(Target::Player(Q)));
        settle(&mut g);
        assert_eq!(g.state.players[1].life, 15);
        let black = put(&mut g, P, "Sorin's Thirst", Hand);
        let other = put(&mut g, Q, "Colossal Dreadmaw", Battlefield);
        cast(&mut g, black, Some(Target::Card(other)));
        settle(&mut g);
        assert_eq!(g.object_view(other).damage, 2 + bonus);
    }
}

#[test]
fn an_attack_observer_follows_the_new_color_among_the_declared_attackers() {
    let _rules = rules();
    let mut g = scenario(P);
    let queen = put(&mut g, P, "Linden, the Steadfast Queen", Battlefield);
    let blue = put(&mut g, P, "Wind Drake", Battlefield);
    replace(&mut g, queen, ChoiceColor::White, ChoiceColor::Blue);
    let mut unchanged = g.clone();
    flows::attack(&mut unchanged, queen);
    assert!(unchanged.state.stack.is_empty());
    flows::attack(&mut g, blue);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
}

#[test]
fn a_block_pair_trigger_reads_the_changed_color_of_the_blocker_it_requires() {
    let _rules = rules();
    for (name, expected) in [("Wind Drake", Graveyard), ("Serra Angel", Battlefield)] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Phyrexian Slayer", Battlefield);
        let blocker = put(&mut g, Q, name, Battlefield);
        replace(&mut g, attacker, ChoiceColor::White, ChoiceColor::Blue);
        flows::attack(&mut g, attacker);
        flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { attacker, blocker });
        branch(&mut g, Action::FinishBlockers);
        settle(&mut g);
        assert_eq!(g.object_view(blocker).zone, expected);
    }
}
