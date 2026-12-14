use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const ATTACH: AuraSpec = AuraSpec {
    kinds: 1,
    relation: -1,
    bonus: EquipmentSpec {
        stats: Stats {
            power: 0,
            toughness: 0,
        },
        keywords: Keywords::NONE,
    },
};

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(ATTACH),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    ..CardRules::EMPTY
};

const LIFE_AURA: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::LifeEventAmount,
        }],
    }],
    ..AURA
};

const DEATH_AURA: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..AURA
};

fn attached(aura: Card) -> (Game, CardId, CardId) {
    let player = Player::P0;
    let mut game = scenario(player);
    let bearer = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let aura = spawn(&mut game, player, aura, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(bearer))
    );
    (game, aura, bearer)
}

fn settle_triggers(game: &mut Game) {
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    settle(game);
}

fn check_source(trigger: &SpellView, controller: Player, grantor: ObjectRef, recipient: ObjectRef) {
    assert_eq!(trigger.controller, controller);
    assert_eq!(trigger.source.unwrap().object, recipient);
    let context = trigger.attachment_trigger.as_ref().unwrap();
    assert_eq!(context.recipient, recipient);
    assert_eq!(context.grantor, grantor);
    assert_eq!(context.static_origin.unwrap().provider, grantor);
}

#[test]
fn attached_life_triggers_belong_to_the_bearer_and_keep_each_gain() {
    let aura = Card::from_name("Ethereal Armor").unwrap();
    let _scope = fixture_rules::activate(&[(aura, &LIFE_AURA)]);
    let player = Player::P0;
    let opponent = player.other();
    let (mut game, aura, bearer) = attached(aura);
    let aura_ref = game.object_ref(aura);
    let bearer_ref = game.object_ref(bearer);
    game.gain_life(player, 4);
    assert!(game.state.pending_triggers.is_empty());

    let mut stripped = game.clone();
    stripped.remove_abilities_exact(
        &[bearer_ref],
        aura_ref,
        player,
        AnimationDuration::Permanent,
    );
    stripped.gain_life(opponent, 2);
    assert!(stripped.state.pending_triggers.is_empty());

    let mut detached = game.clone();
    detached.move_object(aura, Zone::Graveyard);
    detached.gain_life(opponent, 2);
    assert!(detached.state.pending_triggers.is_empty());

    game.gain_life(opponent, 2);
    game.gain_life(opponent, 3);
    assert_eq!(game.state.pending_triggers.len(), 2);
    for (trigger, amount) in game.state.pending_triggers.iter().zip([2, 3]) {
        check_source(trigger, opponent, aura_ref, bearer_ref);
        let event = trigger.life_event.unwrap();
        assert_eq!((event.player, event.amount), (opponent, amount));
    }
    let before_resolution = game.snapshot();
    let mut stale = game.clone();
    stale.move_object(bearer, Zone::Exile);
    stale.move_object(bearer, Zone::Battlefield);
    assert_ne!(stale.object_ref(bearer), bearer_ref);
    settle_triggers(&mut stale);
    assert_eq!(stale.counter_count(bearer, CounterKind::PlusOne), 0);

    game.change_controller(bearer_ref, player);
    settle_triggers(&mut game);
    assert_eq!(game.counter_count(bearer, CounterKind::PlusOne), 5);
    game.restore(&before_resolution).unwrap();
    assert_eq!(game.snapshot(), before_resolution);
    settle_triggers(&mut game);
    assert_eq!(game.counter_count(bearer, CounterKind::PlusOne), 5);
}

#[test]
fn life_gain_during_resolution_can_trigger_an_aura_awaiting_state_based_actions() {
    let aura_definition = Card::from_name("Ethereal Armor").unwrap();
    let _scope = fixture_rules::activate(&[(aura_definition, &LIFE_AURA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let artifact_ref = game.object_ref(artifact);
    assert!(!game.object_view(artifact).is_creature());
    let glyph = put(&mut game, player, "Zoetic Glyph", Zone::Hand);
    cast(&mut game, glyph, Some(Target::Card(artifact)));
    settle(&mut game);
    assert!(game.object_view(artifact).is_creature());
    let aura = spawn(&mut game, player, aura_definition, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(artifact)));
    settle(&mut game);
    let aura_ref = game.object_ref(aura);
    assert_eq!(game.object_view(aura).attached_to, Some(artifact_ref));

    let invoke = put(&mut game, player, "Invoke the Divine", Zone::Hand);
    cast(&mut game, invoke, Some(Target::Card(glyph)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(glyph).zone, Zone::Graveyard);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert!(!game.object_view(artifact).is_creature());
    assert_eq!(game.object_ref(artifact), artifact_ref);
    let trigger = game
        .state
        .stack
        .iter()
        .chain(&game.state.ordering_triggers)
        .chain(&game.state.pending_triggers)
        .find(|packet| packet.life_event.is_some())
        .expect("Invoke gains life while the Aura is still attached");
    check_source(trigger, player, aura_ref, artifact_ref);
    assert_eq!(trigger.life_event.unwrap().amount, 4);
    settle_triggers(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(artifact, CounterKind::PlusOne), 4);
}

#[test]
fn a_bearers_granted_death_trigger_uses_the_pre_batch_attachment() {
    let aura = Card::from_name("Ethereal Armor").unwrap();
    let _scope = fixture_rules::activate(&[(aura, &DEATH_AURA)]);
    let player = Player::P0;
    let opponent = player.other();
    let (mut root, aura, bearer) = attached(aura);
    let aura_ref = root.object_ref(aura);
    let bearer_ref = root.object_ref(bearer);

    let unrelated = put(&mut root, opponent, "Grizzly Bears", Zone::Battlefield);
    root.move_object(unrelated, Zone::Graveyard);
    assert!(root.state.pending_triggers.is_empty());

    for removed in [aura, bearer] {
        let mut stripped = root.clone();
        let removed_ref = stripped.object_ref(removed);
        stripped.remove_abilities_exact(
            &[removed_ref],
            aura_ref,
            player,
            AnimationDuration::Permanent,
        );
        stripped.move_object(bearer, Zone::Graveyard);
        assert!(stripped.state.pending_triggers.is_empty());
    }

    let mut detached = root.clone();
    detached.move_object(aura, Zone::Graveyard);
    detached.move_object(bearer, Zone::Graveyard);
    assert!(detached.state.pending_triggers.is_empty());

    let before = root.death_trigger_sources();
    let events = root.move_objects_raw(&[aura, bearer], Zone::Graveyard);
    root.finish_zone_events(&events, &before);
    assert_eq!(root.state.pending_triggers.len(), 1);
    check_source(
        &root.state.pending_triggers[0],
        opponent,
        aura_ref,
        bearer_ref,
    );
    settle_triggers(&mut root);
    assert_eq!(
        root.state.players[opponent.index()].cards_drawn_this_turn,
        1
    );
    assert_eq!(root.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn attached_death_trigger_is_queued_by_a_paid_spell_and_replays_by_index() {
    let aura = Card::from_name("Ethereal Armor").unwrap();
    let _scope = fixture_rules::activate(&[(aura, &DEATH_AURA)]);
    let player = Player::P0;
    let opponent = player.other();
    let (mut game, aura, bearer) = attached(aura);
    let aura_ref = game.object_ref(aura);
    let bearer_ref = game.object_ref(bearer);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(bearer)));
    act(&mut game, Action::Pass);
    let before = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    indexed
        .apply_index(opponent, game.revision(), index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    assert_eq!(game.object_view(bearer).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    check_source(&game.state.stack[0], opponent, aura_ref, bearer_ref);
    settle(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        1
    );
}

#[test]
fn the_actual_attachment_grants_its_death_trigger_until_the_legend_sba() {
    let aura_definition = Card::from_name("Ethereal Armor").unwrap();
    let _scope = fixture_rules::activate(&[(aura_definition, &DEATH_AURA)]);
    let player = Player::P0;
    for (definition, becomes_creature) in
        [("Ureni, the Song Unending", true), ("The Celestus", false)]
    {
        let (mut game, aura, bearer) = attached(aura_definition);
        let aura_ref = game.object_ref(aura);
        let bearer_ref = game.object_ref(bearer);
        game.change_controller(bearer_ref, player);
        let original = put(&mut game, player, definition, Zone::Battlefield);
        let original_ref = game.object_ref(original);
        let polymorph = put(&mut game, player, "True Polymorph", Zone::Hand);
        announce(
            &mut game,
            polymorph,
            &[Target::Card(bearer), Target::Card(original)],
        );
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(matches!(game.state.pending, Pending::Legend { .. }));
        let copy = game.object_view(bearer);
        assert_eq!(copy.is_creature(), becomes_creature);
        if becomes_creature {
            assert!(copy.keywords.contains(Keywords::PROTECTION_WHITE));
        }
        assert!(!game.battlefield_aura_can_enchant(aura, bearer_ref));
        assert_eq!(game.object_view(aura).attached_to, Some(bearer_ref));

        let mut keep_original = game.clone();
        act(
            &mut keep_original,
            Action::KeepLegend {
                object: original_ref,
            },
        );
        assert_eq!(keep_original.object_view(aura).zone, Zone::Graveyard);
        assert_eq!(keep_original.object_view(bearer).zone, Zone::Graveyard);
        assert_eq!(keep_original.object_view(original).zone, Zone::Battlefield);
        let [trigger] = keep_original.state.stack.as_slice() else {
            panic!("one grant for the dying copy");
        };
        check_source(trigger, player, aura_ref, bearer_ref);
        settle_triggers(&mut keep_original);
        assert_eq!(
            keep_original.state.players[player.index()].cards_drawn_this_turn,
            1
        );

        act(&mut game, Action::KeepLegend { object: bearer_ref });
        assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
        assert_eq!(game.object_view(original).zone, Zone::Graveyard);
        assert_eq!(game.object_view(bearer).zone, Zone::Battlefield);
        assert!(game.state.stack.is_empty());
        settle_triggers(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    }
}
