//! Multicolored reprints and their interactions with costs, combat and hidden zones.
use crate::{
    activation,
    flows::{advance, attack},
    forks::{aim, branch},
    passes, pay_if_pending,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::Keywords, engine::*};

fn priority(g: &mut Game, p: Player) {
    if g.actor() != Some(p) {
        act(g, Action::Pass);
    }
    assert_eq!(g.actor(), Some(p));
}

#[test]
fn beetleform_mage_keeps_its_activation_limit_when_confiscated() {
    let mut g = scenario(P);
    let mage = put(&mut g, Q, "Beetleform Mage", Battlefield);
    let original = g.object_ref(mage);
    let theft = put(&mut g, P, "Confiscate", Hand);
    cast(&mut g, theft, Some(Target::Card(mage)));
    priority(&mut g, Q);
    let cost = [0, 1, 0, 0, 1, 0];
    branch(&mut g, activation(mage, 0));
    branch(&mut g, Action::PayCosts { payment: cost });
    settle(&mut g);
    assert_eq!(g.object_ref(mage), original);
    assert_eq!(g.object_view(mage).controller, P);
    assert_eq!(stats(&g, mage), (4, 4));
    assert!(g.keywords(mage).contains(Keywords::FLYING));
    priority(&mut g, P);
    g.state.players[P.index()].mana = cost;
    reject(&mut g, activation(mage, 0));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Main1
    });
    assert_eq!(stats(&g, mage), (2, 2));
    assert!(!g.keywords(mage).contains(Keywords::FLYING));
    assert_eq!(g.object_view(mage).controller, P);
    priority(&mut g, P);
    g.state.players[P.index()].mana = cost;
    branch(&mut g, activation(mage, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, mage), (4, 4));
}

#[test]
fn beetleform_mage_stays_blocked_after_gaining_flying() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Beetleform Mage", Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Battlefield);
    attack(&mut g, attacker);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    branch(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[P.index()].mana = [0, 1, 0, 0, 1, 0];
    branch(&mut g, activation(attacker, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(attacker).contains(Keywords::FLYING));
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.object_view(blocker).zone, Graveyard);
    assert_eq!(g.object_view(attacker).damage, 2);
    assert_eq!(g.state.players[Q.index()].life, 20);
}

#[test]
fn deputy_of_acquittals_flashes_in_then_can_decline_or_save_a_borrowed_creature() {
    let mut g = scenario(Q);
    let borrowed = put(&mut g, Q, "Bear Cub", Battlefield);
    g.change_controller(g.object_ref(borrowed), P);
    let other = put(&mut g, Q, "Hill Giant", Battlefield);
    let shock = put(&mut g, Q, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Card(borrowed)));
    priority(&mut g, P);
    let deputy = put(&mut g, P, "Deputy of Acquittals", Hand);
    cast(&mut g, deputy, None);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    reject(&mut g, target_card(deputy));
    reject(&mut g, target_card(other));
    reject(&mut g, Action::FinishTargets);
    branch(&mut g, target_card(borrowed));
    passes(&mut g);
    for accept in [false, true] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseOptional { accept });
        assert_eq!(
            child.object_view(borrowed).zone,
            if accept { Hand } else { Battlefield }
        );
        settle(&mut child);
        let final_card = child.object_view(borrowed);
        assert_eq!(final_card.zone, if accept { Hand } else { Graveyard });
        assert_eq!(final_card.owner, Q);
        assert_eq!(child.hand_count(Q), usize::from(accept));
        assert_eq!(child.hand_count(P), 0);
        assert!(child.on_battlefield(deputy));
        assert_eq!(child.object_view(shock).zone, Graveyard);
    }
}

#[test]
fn drown_in_filth_counts_only_the_casters_lands_after_milling_and_freezes_the_result() {
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Armored Wolf-Rider", Battlefield);
    let crypt = put(&mut g, P, "Tormod's Crypt", Battlefield);
    let old = put(&mut g, P, "Island", Graveyard);
    put(&mut g, Q, "Plains", Graveyard);
    let milled =
        ["Forest", "Hill Giant", "Mountain", "Shock"].map(|name| put(&mut g, P, name, Library));
    let before = g.state.players[P.index()].library.clone();
    let spell = put(&mut g, P, "Drown in Filth", Hand);
    cast(&mut g, spell, Some(Target::Card(body)));
    let mut stale = g.clone();
    priority(&mut stale, Q);
    let bounce = put(&mut stale, Q, "Unsummon", Hand);
    cast(&mut stale, bounce, Some(Target::Card(body)));
    settle(&mut stale);
    assert_eq!(stale.object_view(body).zone, Hand);
    assert_eq!(stale.state.players[P.index()].library, before);
    assert_eq!(stale.object_view(spell).zone, Graveyard);

    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.state.players[P.index()].library.len(), before.len() - 4);
    for card in milled {
        assert_eq!(g.object_view(card).zone, Graveyard);
    }
    assert_eq!(stats(&g, body), (1, 3));
    branch(&mut g, activation(crypt, 0));
    aim(&mut g, Target::Player(P));
    pay_if_pending(&mut g);
    settle(&mut g);
    for card in milled.into_iter().chain([old]) {
        assert_eq!(g.object_view(card).zone, Exile);
    }
    assert_eq!(stats(&g, body), (1, 3));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Main1
    });
    assert_eq!(stats(&g, body), (4, 6));
}

#[test]
fn nivix_cyclops_stacks_its_own_cast_triggers_but_still_has_defender_and_obeys_sickness() {
    for fresh in [false, true] {
        let mut g = scenario(P);
        let card = put(
            &mut g,
            P,
            "Nivix Cyclops",
            if fresh { Hand } else { Battlefield },
        );
        if fresh {
            cast(&mut g, card, None);
            settle(&mut g);
        }
        let sorcery = put(&mut g, P, "Divination", Hand);
        let instant = put(&mut g, P, "Shock", Hand);
        let opposing = put(&mut g, Q, "Shock", Hand);
        cast(&mut g, sorcery, None);
        assert_eq!(g.state.stack.len(), 2);
        cast(&mut g, instant, Some(Target::Player(Q)));
        assert_eq!(g.state.stack.len(), 4);
        priority(&mut g, Q);
        cast(&mut g, opposing, Some(Target::Player(P)));
        assert_eq!(g.state.stack.len(), 5);
        passes(&mut g);
        assert_eq!(stats(&g, card), (1, 4));
        passes(&mut g);
        assert_eq!(stats(&g, card), (4, 4));
        settle(&mut g);
        assert_eq!(stats(&g, card), (7, 4));
        assert!(g.keywords(card).contains(Keywords::DEFENDER));
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        if fresh {
            reject(&mut g, Action::Attack { card });
            continue;
        }
        branch(&mut g, Action::Attack { card });
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| {
            g.state.active == Q && g.state.pending == Pending::Attackers
        });
        assert_eq!(g.state.players[Q.index()].life, 11);
        assert_eq!(stats(&g, card), (1, 4));
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| {
            g.state.active == P && g.state.pending == Pending::Attackers
        });
        assert!(!g.object_view(card).tapped);
        assert!(g.keywords(card).contains(Keywords::DEFENDER));
        reject(&mut g, Action::Attack { card });
    }
}

#[test]
fn pilfered_plans_mills_before_the_private_draws_and_loses_every_effect_to_hexproof() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Pilfered Plans", Hand);
    let shield = put(&mut g, Q, "Lazotep Plating", Hand);
    let drawn = ["Hill Giant", "Shock"].map(|name| put(&mut g, P, name, Library));
    let milled = ["Bear Cub", "Island"].map(|name| put(&mut g, P, name, Library));
    let before = g.state.players.each_ref().map(|p| p.library.clone());

    let mut stale = g.clone();
    cast(&mut stale, spell, Some(Target::Player(Q)));
    priority(&mut stale, Q);
    cast(&mut stale, shield, None);
    settle(&mut stale);
    assert_eq!(stale.object_view(spell).zone, Graveyard);
    for (player, library) in stale.state.players.iter().zip(before) {
        assert_eq!(player.library, library);
        assert_eq!(player.cards_drawn_this_turn, 0);
    }

    cast(&mut g, spell, Some(Target::Player(P)));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    let own = g.observe(P);
    let opposing = g.observe(Q);
    for card in milled {
        for view in [&own, &opposing] {
            assert!(
                view.objects
                    .iter()
                    .any(|o| o.id == card && o.zone == Graveyard)
            );
        }
    }
    for card in drawn {
        assert!(own.objects.iter().any(|o| o.id == card && o.zone == Hand));
        assert!(!opposing.objects.iter().any(|o| o.id == card));
    }
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 0);
}

#[test]
fn tithe_drinker_extorts_once_after_its_spell_is_countered_and_gains_the_actual_loss() {
    let mut g = scenario(P);
    let drinker = put(&mut g, P, "Tithe Drinker", Battlefield);
    put(&mut g, P, "Bloodletter of Aclazotz", Battlefield);
    put(&mut g, Q, "Leyline of Sanctity", Battlefield);
    let spell = put(&mut g, P, "Ornithopter", Hand);
    let cancel = put(&mut g, Q, "Cancel", Hand);
    g.state.players[P.index()].mana = [1, 0, 1, 0, 0, 0];
    cast(&mut g, spell, None);
    assert_eq!(g.state.stack.len(), 2);
    assert_eq!(g.state.stack[1].source.unwrap().id, drinker);
    assert!(g.state.stack[1].targets.is_empty());
    priority(&mut g, Q);
    cast(&mut g, cancel, Some(Target::Spell(spell)));
    passes(&mut g);
    assert_eq!(g.object_view(spell).zone, Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    let white = Action::PayResolutionMana {
        payment: [1, 0, 0, 0, 0, 0],
    };
    let black = Action::PayResolutionMana {
        payment: [0, 0, 1, 0, 0, 0],
    };
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [1, 0, 1, 0, 0, 0],
        },
    );
    let mut decline = g.clone();
    branch(&mut decline, Action::DeclineResolutionMana);
    assert_eq!(decline.state.players[P.index()].life, 20);
    assert_eq!(decline.state.players[Q.index()].life, 20);
    branch(&mut g, white);
    reject(&mut g, black);
    assert_eq!(g.state.players[P.index()].mana, [0, 0, 1, 0, 0, 0]);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert_eq!(g.state.players[P.index()].life, 22);
    assert!(g.state.stack.is_empty());

    // Bloodletter changes the life lost, while lifelink uses damage dealt.
    attack(&mut g, drinker);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[Q.index()].life, 14);
    assert_eq!(g.state.players[P.index()].life, 24);
}

#[test]
fn unflinching_courage_grants_trample_and_redundant_lifelink_gains_life_only_once() {
    for (name, toughness, original) in [
        ("Bear Cub", 2, Keywords::NONE),
        ("Tithe Drinker", 1, Keywords::LIFELINK),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, Q, name, Battlefield);
        let blocker = put(&mut g, P, "Ornithopter", Battlefield);
        let aura = put(&mut g, P, "Unflinching Courage", Hand);
        cast(&mut g, aura, Some(Target::Card(attacker)));
        settle(&mut g);
        assert_eq!(
            g.object_view(aura).attached_to,
            Some(g.object_ref(attacker))
        );
        assert_eq!(stats(&g, attacker), (4, toughness + 2));
        assert!(
            g.keywords(attacker)
                .contains(Keywords::TRAMPLE.union(Keywords::LIFELINK))
        );
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| {
            g.state.active == Q && g.state.step == Step::Main1
        });
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        passes(&mut g);
        let target = Target::Card(blocker);
        reject(&mut g, Action::AssignDamage { target, amount: 1 });
        branch(&mut g, Action::AssignDamage { target, amount: 2 });
        assert_eq!(g.object_view(blocker).zone, Graveyard);
        assert_eq!(g.state.players[P.index()].life, 18);
        assert_eq!(g.state.players[Q.index()].life, 24);
        priority(&mut g, P);
        let remove = put(&mut g, P, "Disenchant", Hand);
        g.state.players[P.index()].mana = [1, 0, 0, 0, 0, 1];
        cast(&mut g, remove, Some(Target::Card(aura)));
        settle(&mut g);
        assert_eq!(g.object_view(aura).zone, Graveyard);
        assert_eq!(stats(&g, attacker), (2, toughness));
        assert_eq!(g.keywords(attacker), original);
    }
}

#[test]
fn viashino_firstblade_and_spike_jester_attack_immediately_but_only_the_entry_bonus_expires() {
    let mut g = scenario(P);
    let rider = put(&mut g, P, "Armored Wolf-Rider", Hand);
    let jester = put(&mut g, P, "Spike Jester", Hand);
    let blade = put(&mut g, P, "Viashino Firstblade", Hand);
    g.state.players[P.index()].mana = [2, 0, 1, 2, 1, 4];
    for (card, payment) in [
        (rider, [1, 0, 0, 0, 1, 3]),
        (jester, [0, 0, 1, 1, 0, 0]),
        (blade, [1, 0, 0, 1, 0, 1]),
    ] {
        act(&mut g, Action::AnnounceCast { card });
        branch(&mut g, Action::PayCosts { payment });
        passes(&mut g);
        if card == blade {
            assert_eq!(g.state.stack.len(), 1);
            assert_eq!(stats(&g, blade), (2, 2));
            passes(&mut g);
        }
    }
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(stats(&g, rider), (4, 6));
    assert!(!g.object_has_rules_abilities(rider));
    assert!(g.has_subtype(rider, "Elf") && g.has_subtype(rider, "Knight"));
    assert!(g.has_subtype(jester, "Goblin") && g.has_subtype(jester, "Warrior"));
    assert!(g.has_subtype(blade, "Lizard") && g.has_subtype(blade, "Soldier"));
    assert_eq!(stats(&g, jester), (3, 1));
    assert_eq!(stats(&g, blade), (4, 4));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: rider });
    for card in [blade, jester] {
        assert!(g.keywords(card).contains(Keywords::HASTE));
        branch(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Main1
    });
    assert_eq!(g.state.players[Q.index()].life, 13);
    assert_eq!(stats(&g, blade), (2, 2));
    assert_eq!(stats(&g, jester), (3, 1));
    assert!(g.keywords(blade).contains(Keywords::HASTE));
    assert!(g.keywords(jester).contains(Keywords::HASTE));
}
