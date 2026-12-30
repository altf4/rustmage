//! A kind-qualified simultaneous discard is one event for its printed trigger limit.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::DiscardedKindsOneOrMore {
            relation: CastRelation::You,
            kinds: 16,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 2, 0, 0,
        ]))],
    }],
    ..CardRules::EMPTY
};

#[test]
fn simultaneous_artifacts_queue_one_normal_trigger_for_that_source_each_turn() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCHER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let nonartifact = put(&mut game, player, "Forest", Zone::Hand);
        let opposing = put(&mut game, player.other(), "Short Bow", Zone::Hand);
        game.discard_batch(&[nonartifact, opposing], None);
        assert!(game.state.pending_triggers.is_empty());
        let one = put(&mut game, player, "Short Bow", Zone::Hand);
        let two = put(&mut game, player, "Short Bow", Zone::Hand);
        let land = put(&mut game, player, "Forest", Zone::Hand);
        let red = game.state.players[player.index()].mana[3];
        game.discard_batch(&[one, two, land], None);
        assert_eq!(game.state.pending_triggers.len(), 1);
        assert_eq!(
            game.state.pending_triggers[0].discard_event.unwrap().amount,
            2
        );
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.players[player.index()].mana[3], red);

        let third = put(&mut game, player, "Short Bow", Zone::Hand);
        game.discard_batch(&[third], None);
        assert!(game.state.pending_triggers.is_empty());
        let mut branch = game.clone();
        let spell = put(&mut branch, player, "Spider-Sense", Zone::Hand);
        let trigger = branch.state.stack.last().unwrap().id;
        cast(&mut branch, spell, Some(Target::Stack(trigger)));
        settle(&mut branch);
        assert_eq!(branch.state.stack.len(), 0);
        let another = put(&mut branch, player, "Short Bow", Zone::Hand);
        branch.discard_batch(&[another], None);
        assert!(branch.state.pending_triggers.is_empty());

        settle(&mut game);
        assert_eq!(game.state.players[player.index()].mana[3], red + 2);
        game.state.turn += 1;
        game.state.active = player.other();
        game.begin_turn();
        let fresh = put(&mut game, player, "Short Bow", Zone::Hand);
        game.discard_batch(&[fresh], None);
        assert_eq!(game.state.pending_triggers.len(), 1);
        assert_eq!(
            game.state.pending_triggers[0].discard_event.unwrap().amount,
            1
        );
    }
}

const PARTITION_DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        &[Instruction::RevealTargetHandDiscardManaValuePartition(3)],
    ),
    ..CardRules::EMPTY
};

fn hand_choice(game: &Game, card: CardId) -> Action {
    Action::ChooseHandCard {
        object: Some(game.object_ref(card)),
    }
}

#[test]
fn revealed_mana_value_groups_choose_exact_cards_then_discard_once() {
    let spell = Card::from_name("Duress").unwrap();
    let _rules =
        fixture_rules::activate(&[(spell, &PARTITION_DISCARD), (Card::HillGiant, &WATCHER)]);
    let actor = Player::P0;
    let victim = actor.other();
    let mut game = scenario(actor);
    put(&mut game, victim, "Hill Giant", Zone::Battlefield);
    let spell = spawn(&mut game, actor, spell, Zone::Hand);
    let low = put(&mut game, victim, "Mind Stone", Zone::Hand);
    let low_alternative = put(&mut game, victim, "Murder", Zone::Hand);
    let high = put(&mut game, victim, "Solemn Simulacrum", Zone::Hand);
    let high_alternative = put(&mut game, victim, "Serra Angel", Zone::Hand);
    let land = put(&mut game, victim, "Island", Zone::Hand);
    let library = put(&mut game, victim, "Opt", Zone::Library);
    assert!(game.observe(actor).known_hand.is_empty());
    cast(&mut game, spell, Some(Target::Player(victim)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    assert_eq!(game.actor(), Some(actor));
    let public = game.observe(actor);
    let view = public.hand_choice.unwrap();
    assert_eq!(
        view.candidates,
        [game.object_ref(low), game.object_ref(low_alternative)]
    );
    for card in [low, low_alternative, high, high_alternative, land] {
        assert!(public.known_hand.contains(&game.object_ref(card)));
    }
    assert!(!public.known_hand.contains(&game.object_ref(library)));
    assert!(game.observe(victim).hand_choice.is_none());
    for card in [high, land, library] {
        let action = hand_choice(&game, card);
        reject(&mut game, action);
    }
    reject(&mut game, Action::ChooseHandCard { object: None });

    let low_choice = hand_choice(&game, low);
    act(&mut game, low_choice);
    assert_eq!(game.object_view(low).zone, Zone::Hand);
    assert_eq!(game.object_view(high).zone, Zone::Hand);
    assert_eq!(
        game.state.players[victim.index()].cards_discarded_this_turn,
        0
    );
    let view = game.observe(actor).hand_choice.unwrap();
    assert_eq!(view.selected, [game.object_ref(low)]);
    assert_eq!(
        view.candidates,
        [game.object_ref(high), game.object_ref(high_alternative)]
    );
    let invalid_second = hand_choice(&game, low_alternative);
    reject(&mut game, invalid_second);

    let high_choice = hand_choice(&game, high);
    let snapshot = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == high_choice)
        .unwrap();
    let mut branch = game.clone();
    branch.apply_index(actor, branch.revision(), index).unwrap();
    act(&mut game, high_choice);
    assert_eq!(branch.snapshot(), game.snapshot());
    branch.restore(&snapshot).unwrap();
    assert_eq!(branch.snapshot(), snapshot);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].discard_event.unwrap().amount, 2);
    assert_eq!(game.object_view(low).zone, Zone::Graveyard);
    assert_eq!(game.object_view(high).zone, Zone::Graveyard);
    for card in [land, low_alternative, high_alternative] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
}

const DISCARD_REDIRECT: CardRules = CardRules {
    effect: Effect::Land,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentCausedDiscardMayRevealToLibraryTop],
    }],
    ..CardRules::EMPTY
};

const FORCE_DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::Fixed(1),
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opposing_effect_discard_offers_private_replacement_to_the_holder() {
    let redirect = Card::from_name("Forest").unwrap();
    let spell = Card::from_name("Duress").unwrap();
    let _rules = fixture_rules::activate(&[
        (redirect, &DISCARD_REDIRECT),
        (spell, &FORCE_DISCARD),
        (Card::HillGiant, &WATCHER),
    ]);
    let actor = Player::P0;
    let victim = actor.other();
    let mut game = scenario(actor);
    spawn(&mut game, victim, redirect, Zone::Battlefield);
    put(&mut game, victim, "Hill Giant", Zone::Battlefield);
    let spell = spawn(&mut game, actor, spell, Zone::Hand);
    let chosen = put(&mut game, victim, "Solemn Simulacrum", Zone::Hand);
    let held = put(&mut game, victim, "Island", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(victim)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Discard { card: chosen });
    assert_eq!(game.decision_kind(), Some(DecisionKind::ZoneReplacement));
    assert_eq!(game.actor(), Some(victim));
    assert_eq!(game.object_view(chosen).zone, Zone::Hand);
    assert_eq!(game.object_view(held).zone, Zone::Hand);
    assert!(
        game.observe(victim).zone_replacement_choice.unwrap().card
            == Some(Card::from_name("Solemn Simulacrum").unwrap())
    );
    assert!(game.observe(actor).zone_replacement_choice.is_none());
    assert!(game.observe(actor).zone_reveals.is_empty());

    let mut declined = game.clone();
    act(
        &mut declined,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::DeclineDiscardToLibraryTop,
        },
    );
    assert_eq!(declined.object_view(chosen).zone, Zone::Graveyard);
    assert!(declined.observe(actor).zone_reveals.is_empty());
    assert_eq!(declined.state.stack[0].discard_event.unwrap().amount, 1);

    act(
        &mut game,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::RevealDiscardToLibraryTop,
        },
    );
    assert_eq!(game.top_library_card(victim), Some(chosen));
    assert_eq!(game.object_view(chosen).zone, Zone::Library);
    assert_eq!(game.state.stack[0].discard_event.unwrap().amount, 1);
    let reveals = game.observe(actor).zone_reveals;
    assert_eq!(reveals.len(), 1);
    assert_eq!(
        reveals[0].card,
        Card::from_name("Solemn Simulacrum").unwrap()
    );
    assert_eq!(reveals[0].from, Zone::Hand);
    act(&mut game, Action::Pass);
    for viewer in [actor, victim] {
        let observation = game.observe(viewer);
        assert!(observation.zone_reveals.is_empty());
        assert_eq!(
            observation.known_library_top[victim.index()].map(|known| known.card),
            Some(reveals[0].card),
        );
    }
}

#[test]
fn opposing_discard_library_replacement_competes_with_madness() {
    let redirect = Card::from_name("Forest").unwrap();
    let spell = Card::from_name("Duress").unwrap();
    let self_discard = Card::from_name("Opt").unwrap();
    const OWN_DISCARD: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::discard(1)]),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (redirect, &DISCARD_REDIRECT),
        (spell, &FORCE_DISCARD),
        (self_discard, &OWN_DISCARD),
    ]);
    let actor = Player::P0;
    let victim = actor.other();
    let mut game = scenario(actor);
    spawn(&mut game, victim, redirect, Zone::Battlefield);
    let spell = spawn(&mut game, actor, spell, Zone::Hand);
    let chosen = put(&mut game, victim, "Fiery Temper", Zone::Hand);
    put(&mut game, victim, "Island", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(victim)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Discard { card: chosen });
    let view = game.observe(victim).zone_replacement_choice.unwrap();
    assert_eq!(
        view.choices,
        [
            ZoneReplacementKind::Madness,
            ZoneReplacementKind::RevealDiscardToLibraryTop
        ]
    );
    reject(
        &mut game,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::DeclineDiscardToLibraryTop,
        },
    );
    let mut exile = game.clone();
    act(
        &mut exile,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::Madness,
        },
    );
    assert_eq!(exile.object_view(chosen).zone, Zone::Exile);
    assert_eq!(exile.state.stack.len(), 1);
    act(
        &mut game,
        Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::RevealDiscardToLibraryTop,
        },
    );
    assert_eq!(game.top_library_card(victim), Some(chosen));
    assert!(game.state.stack.is_empty());

    let mut own = scenario(victim);
    spawn(&mut own, victim, redirect, Zone::Battlefield);
    let spell = spawn(&mut own, victim, self_discard, Zone::Hand);
    let chosen = put(&mut own, victim, "Fiery Temper", Zone::Hand);
    put(&mut own, victim, "Island", Zone::Hand);
    cast(&mut own, spell, None);
    act(&mut own, Action::Pass);
    act(&mut own, Action::Pass);
    act(&mut own, Action::Discard { card: chosen });
    assert_eq!(own.object_view(chosen).zone, Zone::Exile);
    assert_eq!(own.state.stack.len(), 1);
    assert!(own.observe(victim).zone_replacement_choice.is_none());
}

#[test]
fn simultaneous_library_top_discards_leave_the_revealed_order_private() {
    const DISCARD_TWO: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        ),
        ..CardRules::EMPTY
    };
    let redirect = Card::from_name("Forest").unwrap();
    let spell = Card::from_name("Duress").unwrap();
    let _rules = fixture_rules::activate(&[(redirect, &DISCARD_REDIRECT), (spell, &DISCARD_TWO)]);
    let actor = Player::P0;
    let victim = actor.other();
    let mut game = scenario(actor);
    spawn(&mut game, victim, redirect, Zone::Battlefield);
    let spell = spawn(&mut game, actor, spell, Zone::Hand);
    let first = put(&mut game, victim, "Mind Stone", Zone::Hand);
    let second = put(&mut game, victim, "Solemn Simulacrum", Zone::Hand);
    let third = put(&mut game, victim, "Island", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(victim)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Discard { card: first });
    act(&mut game, Action::Discard { card: second });
    for _ in 0..2 {
        let view = game.observe(victim).zone_replacement_choice.unwrap();
        assert_eq!(view.owner, victim);
        act(
            &mut game,
            Action::ChooseZoneReplacement {
                effect: ZoneReplacementKind::RevealDiscardToLibraryTop,
            },
        );
    }
    assert_eq!(game.actor(), Some(victim));
    let choices = [first, second].map(|card| Action::OrderDiscardedLibraryTop {
        object: game.object_ref(card),
    });
    let mut menu = game.legal_actions();
    menu.retain(|a| *a != Action::Concede);
    assert_eq!(menu, choices);
    let unchosen = game.object_ref(third);
    reject(
        &mut game,
        Action::OrderDiscardedLibraryTop { object: unchosen },
    );
    let before = game.snapshot();
    let first_index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choices[0])
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(victim, indexed.revision(), first_index)
        .unwrap();
    let mut different = game.clone();
    act(&mut game, choices[0].clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    act(&mut different, choices[1].clone());
    assert_eq!(game.top_library_card(victim), Some(first));
    assert_eq!(different.top_library_card(victim), Some(second));
    assert_eq!(
        game.state.players[victim.index()].cards_discarded_this_turn,
        2
    );
    assert_eq!(game.observe(actor).zone_reveals.len(), 2);
    assert_eq!(
        serde_json::to_value(game.observe(actor)).unwrap(),
        serde_json::to_value(different.observe(actor)).unwrap(),
    );
}

#[test]
fn a_missing_mana_value_group_never_permits_a_substitute_or_decline() {
    let spell = Card::from_name("Duress").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &PARTITION_DISCARD)]);
    let actor = Player::P0;
    let victim = actor.other();
    for (first, second, has_match) in [
        ("Mind Stone", "Murder", true),
        ("Solemn Simulacrum", "Serra Angel", true),
        ("Island", "Forest", false),
    ] {
        let mut game = scenario(actor);
        let spell = spawn(&mut game, actor, spell, Zone::Hand);
        let first = put(&mut game, victim, first, Zone::Hand);
        let second = put(&mut game, victim, second, Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(victim)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let view = game.observe(actor);
        assert!(view.known_hand.contains(&game.object_ref(first)));
        assert!(view.known_hand.contains(&game.object_ref(second)));
        if has_match {
            let choice = view.hand_choice.unwrap();
            assert_eq!(choice.required, 1);
            assert_eq!(
                choice.candidates,
                [game.object_ref(first), game.object_ref(second)]
            );
            reject(&mut game, Action::ChooseHandCard { object: None });
            let exact = hand_choice(&game, first);
            act(&mut game, exact);
            assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        }
        assert!(game.observe(actor).hand_choice.is_none());
        assert_eq!(game.object_view(second).zone, Zone::Hand);
    }
}
