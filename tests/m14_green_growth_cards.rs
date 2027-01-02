use crate::{
    activation,
    flows::{advance, attack, cast_x},
    forks::{aim, branch},
    passes, pay_if_pending,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

#[test]
fn savage_summoning_protects_itself_and_the_next_horde_cast_through_a_counterspell() {
    for count in 1..=2 {
        let mut g = scenario(P);
        g.state.step = Step::BeginCombat;
        put(&mut g, P, "Garruk's Horde", Battlefield);
        let card = put(&mut g, P, "Kalonian Hydra", Library);
        reject(&mut g, Action::AnnounceCast { card });
        for _ in 0..count {
            let grant = put(&mut g, P, "Savage Summoning", Hand);
            cast(&mut g, grant, None);
            act(&mut g, Action::Pass);
            let cancel = put(&mut g, Q, "Cancel", Hand);
            cast(&mut g, cancel, Some(Target::Spell(grant)));
            settle(&mut g);
        }
        let later = put(&mut g, P, "Bear Cub", Hand);
        assert_eq!(
            g.observe(Q).players[0]
                .turn_cast_grants
                .unwrap()
                .next_uncounterable_creature_flash_counters,
            count
        );
        branch(&mut g, Action::AnnounceCast { card });
        reject(&mut g, Action::PayCosts { payment: [0; 6] });
        pay(&mut g);
        let counter = put(&mut g, Q, "Bone to Ash", Hand);
        act(&mut g, Action::Pass);
        cast(&mut g, counter, Some(Target::Spell(card)));
        settle(&mut g);
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
        assert_eq!(g.object_view(card).zone, Battlefield);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 4 + count);
        reject(&mut g, Action::AnnounceCast { card: later });
        g.state.step = Step::Main2;
        cast(&mut g, later, None);
        settle(&mut g);
        assert_eq!(stats(&g, later), (2, 2));
    }
}

#[test]
fn kalonian_attack_doubles_only_current_friendly_creatures_plus_counters() {
    let mut g = scenario(P);
    let hydra = put(&mut g, P, "Kalonian Hydra", Hand);
    cast(&mut g, hydra, None);
    settle(&mut g);
    assert_eq!(stats(&g, hydra), (4, 4));
    assert!(g.keywords(hydra).contains(Keywords::TRAMPLE));
    let [ally, enemy] = [P, Q].map(|p| put(&mut g, p, "Bear Cub", Battlefield));
    let land = put(&mut g, P, "Forest", Battlefield);
    for id in [ally, enemy, land] {
        g.add_counter(id, CounterKind::PlusOne, 2);
    }
    g.add_counter(hydra, CounterKind::Charge, 1);
    g.state.objects[hydra as usize].summoning_sick = false;
    attack(&mut g, hydra);
    assert_eq!(g.state.stack.len(), 1);
    g.change_controller(g.object_ref(ally), Q);
    g.change_controller(g.object_ref(enemy), P);
    settle(&mut g);
    assert_eq!(stats(&g, hydra), (8, 8));
    assert_eq!(g.counter_count(hydra, CounterKind::Charge), 1);
    assert_eq!(g.counter_count(land, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, ally), (4, 4));
    assert_eq!(stats(&g, enemy), (6, 6));
}

#[test]
fn vastwood_distributes_all_its_last_counters_without_targeting_or_none() {
    let mut g = scenario(P);
    let hydra = put(&mut g, P, "Vastwood Hydra", Hand);
    let first = put(&mut g, P, "Bear Cub", Battlefield);
    let opponent = put(&mut g, Q, "Bear Cub", Battlefield);
    cast_x(&mut g, hydra, 3, &[]);
    settle(&mut g);
    assert_eq!(stats(&g, hydra), (3, 3));
    let murder = put(&mut g, P, "Murder", Hand);
    cast(&mut g, murder, Some(Target::Card(hydra)));
    passes(&mut g);
    assert_eq!(g.object_view(hydra).zone, Graveyard);
    assert!(g.state.stack[0].targets.is_empty());
    let later = put(&mut g, P, "Hill Giant", Battlefield);
    passes(&mut g);
    let decline = Action::ChooseOptional { accept: false };
    let mut none = g.clone();
    branch(&mut none, decline.clone());
    settle(&mut none);
    assert_eq!(stats(&none, first), (2, 2));
    let pick = |object| Action::ChooseEffectObject { object };
    let wrong = pick(g.object_ref(opponent));
    reject(&mut g, wrong);
    for (index, id) in [first, later, first].into_iter().enumerate() {
        let action = pick(g.object_ref(id));
        branch(&mut g, action);
        if index == 0 {
            reject(&mut g, decline.clone());
        }
    }
    settle(&mut g);
    assert_eq!(stats(&g, first), (4, 4));
    assert_eq!(stats(&g, later), (4, 4));
    assert_eq!(stats(&g, opponent), (2, 2));
}

#[test]
fn vastwood_uses_lki_before_state_based_cancellation_of_opposite_counters() {
    for x in [0, 2] {
        let mut g = scenario(P);
        let hydra = put(&mut g, P, "Vastwood Hydra", Hand);
        let body = put(&mut g, P, "Bear Cub", Battlefield);
        cast_x(&mut g, hydra, x, &[]);
        passes(&mut g);
        if x > 0 {
            g.add_counter(hydra, CounterKind::MinusOne, 3);
            g.give_priority();
            g.prepare_triggers();
            advance(&mut g, |g| {
                matches!(g.state.pending, Pending::EffectChoice { .. })
            });
            for _ in 0..x {
                let object = g.object_ref(body);
                branch(&mut g, Action::ChooseEffectObject { object });
            }
        }
        settle(&mut g);
        assert_eq!(g.object_view(hydra).zone, Graveyard);
        assert_eq!(g.counter_count(body, CounterKind::PlusOne), x as u64);
    }
}

#[test]
fn wurm_counts_life_gained_before_entry_even_if_it_was_all_lost() {
    let mut g = scenario(P);
    let boar = put(&mut g, P, "Brindle Boar", Battlefield);
    let worm = put(&mut g, P, "Voracious Wurm", Hand);
    let mut base = g.clone();
    cast(&mut base, worm, None);
    settle(&mut base);
    assert_eq!(stats(&base, worm), (2, 2));
    cast(&mut g, worm, None);
    branch(&mut g, activation(boar, 0));
    pay_if_pending(&mut g);
    passes(&mut g);
    assert_eq!(g.state.players[0].life, 24);
    for _ in 0..2 {
        let shock = put(&mut g, P, "Shock", Hand);
        cast(&mut g, shock, Some(Target::Player(P)));
        passes(&mut g);
    }
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.counter_count(worm, CounterKind::PlusOne), 4);
    assert_eq!(stats(&g, worm), (6, 6));
}

#[test]
fn oath_targets_on_entry_then_chooses_whether_to_put_the_counter() {
    let mut g = scenario(P);
    let oath = put(&mut g, P, "Oath of the Ancient Wood", Hand);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    cast(&mut g, oath, None);
    passes(&mut g);
    reject(&mut g, target_card(oath));
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(enemy));
    passes(&mut g);
    for accept in [true, false] {
        let mut child = g.clone();
        branch(&mut child, Action::ChooseOptional { accept });
        settle(&mut child);
        assert_eq!(
            child.counter_count(enemy, CounterKind::PlusOne),
            u64::from(accept)
        );
    }
    branch(&mut g, Action::ChooseOptional { accept: false });
    settle(&mut g);
    let wolf = put(&mut g, P, "Nyxborn Wolf", Hand);
    cast(&mut g, wolf, None);
    passes(&mut g);
    aim(&mut g, Target::Card(wolf));
    g.move_object(oath, Exile);
    passes(&mut g);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(stats(&g, wolf), (4, 2));
}

#[test]
fn megantic_stacks_with_predatory_on_all_friendly_sliver_creatures() {
    let mut g = scenario(P);
    let big = put(&mut g, P, "Megantic Sliver", Battlefield);
    assert_eq!(stats(&g, big), (6, 6));
    let small = put(&mut g, P, "Predatory Sliver", Battlefield);
    let mimic = put(&mut g, P, "Universal Automaton", Battlefield);
    let foreign = put(&mut g, Q, "Sliver Construct", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, big), (7, 7));
    assert_eq!(stats(&g, small), (5, 5));
    assert_eq!(stats(&g, mimic), (5, 5));
    assert_eq!(stats(&g, foreign), (2, 2));
    assert_eq!(stats(&g, bear), (2, 2));
    g.change_controller(g.object_ref(big), Q);
    assert_eq!(stats(&g, small), (2, 2));
    assert_eq!(stats(&g, foreign), (5, 5));
    g.move_object(big, Exile);
    assert_eq!(stats(&g, foreign), (2, 2));
}

#[test]
fn manaweft_grants_the_five_colors_and_funds_a_real_spell_with_haste() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Manaweft Sliver", Hand);
    let body = put(&mut g, P, "Sliver Construct", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Sliver Construct", Battlefield);
    cast(&mut g, source, None);
    settle(&mut g);
    g.state.players[0].mana = [0; 6];
    let grantor = g.object_ref(source);
    let tap = |card, production| Action::TapGrantedMana {
        card,
        grantor,
        production,
    };
    let blue = [0, 1, 0, 0, 0, 0];
    for id in [source, bear, enemy] {
        reject(&mut g, tap(id, blue));
    }
    reject(&mut g, tap(body, [0, 0, 0, 0, 0, 1]));
    for i in 0..5 {
        let mut child = g.clone();
        let mut mana = [0; 6];
        mana[i] = 1;
        branch(&mut child, tap(body, mana));
        assert_eq!(child.state.players[0].mana, mana);
        assert!(child.object_view(body).tapped);
        reject(&mut child, tap(body, blue));
    }
    let spell = put(&mut g, P, "Think Twice", Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let haste = put(&mut g, P, "Blur Sliver", Battlefield);
    g.state.objects[haste as usize].tapped = true;
    assert!(g.legal_actions().contains(&tap(source, blue)));
    branch(&mut g, Action::AnnounceCast { card: spell });
    let attempt = g.observe(P).attempt.unwrap().attempt_id;
    let plan = g
        .auto_pay_mana(P, g.revision(), attempt, &Default::default())
        .unwrap();
    assert_eq!(plan.status, rustmage::AutoTapStatus::Completed);
    assert!(g.object_view(source).tapped && g.object_view(body).tapped);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}
