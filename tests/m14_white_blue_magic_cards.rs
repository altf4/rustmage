use crate::{
    activation,
    flows::{advance, attack},
    forks::{aim, branch},
    passes, pay_if_pending,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

#[test]
fn brave_the_elements_freezes_the_current_friendly_white_creatures_on_resolution() {
    let mut g = scenario(P);
    let gold = put(&mut g, P, "Swiftblade Vindicator", Battlefield);
    let other = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Savannah Lions", Battlefield);
    let brave = put(&mut g, P, "Brave the Elements", Hand);
    cast(&mut g, brave, None);
    let early = put(&mut g, P, "Savannah Lions", Battlefield);
    passes(&mut g);
    reject(&mut g, Action::Pass);
    for color in ChoiceColor::ALL {
        let mut line = g.clone();
        branch(&mut line, Action::ChooseResolutionColor { color });
        settle(&mut line);
        let late = put(&mut line, P, "Savannah Lions", Battlefield);
        let keyword = Keywords::protection_from_color(color);
        for id in [early, gold] {
            assert!(line.keywords(id).contains(keyword));
        }
        for id in [other, enemy, late] {
            assert!(!line.keywords(id).contains(keyword));
        }
        line.finish_cleanup();
        for id in [early, gold] {
            assert!(!line.keywords(id).contains(keyword));
        }
    }
}

#[test]
fn paladin_excludes_only_opposing_black_or_red_spells_and_hits_first_with_lifelink() {
    let mut g = scenario(P);
    let paladin = put(&mut g, P, "Fiendslayer Paladin", Battlefield);
    let bear = put(&mut g, Q, "Grizzly Bears", Battlefield);
    let ping = put(&mut g, Q, "Prodigal Pyromancer", Battlefield);
    assert_eq!(stats(&g, paladin), (2, 2));
    for (caster, name, legal) in [
        (P, "Shock", true),
        (Q, "Shock", false),
        (Q, "Doom Blade", false),
        (Q, "Unsummon", true),
    ] {
        let mut line = g.clone();
        let card = put(&mut line, caster, name, Hand);
        if caster == Q {
            act(&mut line, Action::Pass);
        }
        branch(&mut line, Action::AnnounceCast { card });
        if legal {
            branch(&mut line, target_card(paladin));
        } else {
            reject(&mut line, target_card(paladin));
        }
    }
    act(&mut g, Action::Pass);
    branch(&mut g, activation(ping, 0));
    aim(&mut g, Target::Card(paladin));
    pay_if_pending(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(paladin).damage, 1);
    attack(&mut g, paladin);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    branch(
        &mut g,
        Action::Block {
            attacker: paladin,
            blocker: bear,
        },
    );
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.object_view(bear).zone, Graveyard);
    assert_eq!(g.object_view(paladin).zone, Battlefield);
    assert_eq!(g.state.players[0].life, 22);
}

#[test]
fn pay_no_heed_prevents_a_chosen_hexproof_attacker_but_not_the_other_attacker() {
    let mut g = scenario(Q);
    let wolf = put(&mut g, Q, "Witchstalker", Battlefield);
    let companion = put(&mut g, Q, "Bear Cub", Battlefield);
    let plains = put(&mut g, P, "Plains", Battlefield);
    let shield = put(&mut g, P, "Pay No Heed", Hand);
    let wrong = put(&mut g, P, "Shock", Hand);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [wolf, companion] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::TapMana { card: plains });
    cast(&mut g, shield, None);
    passes(&mut g);
    let hidden = g.object_ref(wrong);
    reject(&mut g, Action::ChooseDamageSource { source: hidden });
    for (id, damage) in [(wolf, 2), (companion, 3)] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::ChooseDamageSource {
                source: g.object_ref(id),
            },
        );
        advance(&mut child, |g| g.state.step == Step::Main2);
        assert_eq!(child.state.players[0].life, 20 - damage);
    }
}

#[test]
fn choosing_a_spell_in_response_prevents_that_hit_only() {
    let mut g = scenario(Q);
    let [first, second] = [(); 2].map(|_| put(&mut g, Q, "Shock", Hand));
    cast(&mut g, first, Some(Target::Player(P)));
    let source = g.object_ref(first);
    act(&mut g, Action::Pass);
    let shield = put(&mut g, P, "Pay No Heed", Hand);
    cast(&mut g, shield, None);
    passes(&mut g);
    branch(&mut g, Action::ChooseDamageSource { source });
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
    cast(&mut g, second, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
}

#[test]
fn silence_leaves_earlier_spells_responses_activations_and_land_plays_intact() {
    let mut g = scenario(Q);
    let [first, response, later] = [(); 3].map(|_| put(&mut g, Q, "Shock", Hand));
    let land = put(&mut g, Q, "Forest", Hand);
    let bolt = put(&mut g, Q, "Rift Bolt", Hand);
    let suspend = Action::AnnounceSuspend {
        object: g.object_ref(bolt),
    };
    assert!(g.legal_actions().contains(&suspend));
    let rod = put(&mut g, Q, "Rod of Ruin", Battlefield);
    let silence = put(&mut g, P, "Silence", Hand);
    cast(&mut g, first, Some(Target::Player(P)));
    act(&mut g, Action::Pass);
    cast(&mut g, silence, None);
    act(&mut g, Action::Pass);
    cast(&mut g, response, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 16);
    for id in [first, response, silence] {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
    reject(&mut g, Action::AnnounceCast { card: later });
    reject(&mut g, suspend);
    branch(&mut g, Action::PlayLand { card: land });
    branch(&mut g, activation(rod, 0));
    aim(&mut g, Target::Player(P));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 15);
    act(&mut g, Action::Pass);
    let ours = put(&mut g, P, "Shock", Hand);
    cast(&mut g, ours, Some(Target::Player(Q)));
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    g.finish_cleanup();
    g.state.players[1].mana = [8; 6];
    g.state.priority = Q;
    g.state.pending = Pending::Priority;
    cast(&mut g, later, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 13);
}

#[test]
fn quicken_draws_first_then_allows_only_the_next_sorcery_to_be_cast_off_turn() {
    let mut g = scenario(Q);
    let next = put(&mut g, P, "Divination", Library);
    let later = put(&mut g, P, "Divination", Hand);
    let quick = put(&mut g, P, "Quicken", Hand);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: later });
    cast(&mut g, quick, None);
    settle(&mut g);
    assert_eq!(g.object_view(next).zone, Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::AnnounceCast { card: next });
    reject(&mut g, Action::PayCosts { payment: [0; 6] });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: later });
}
