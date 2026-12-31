use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const RENOWN: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::RENOWN,
    &[
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        Instruction::BecomeRenowned,
    ],
);

const RENOWN_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[RENOWN, RENOWN],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::VIGILANCE).when(StatValue::SourceRenowned),
            ),
            StaticAbilityFragment::TapMana {
                recipients: ManaRecipients::Source,
                condition: Some(StatValue::SourceRenowned),
                production: ManaProduction::any_color(1),
            },
        ],
    }],
    ..CardRules::EMPTY
};

const RENOWN_WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BecomesRenowned { source_only: false },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

fn hit(game: &mut Game, source: CardId, target: Target, combat: bool) {
    let event = DamageEvent {
        source: game.damage_source(source),
        target,
        amount: 1,
        combat,
        preventable: true,
    };
    game.apply_damage_batch(&[event]);
    assert!(!game.advance_replacements(false));
    game.prepare_triggers();
}

fn order_triggers(game: &mut Game) {
    for _ in 0..2 {
        let Some(order) = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::PutTrigger { .. }))
        else {
            return;
        };
        act(game, order);
    }
}

#[test]
fn renown_checks_actual_player_combat_damage_and_marks_the_source_only_once() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Grizzly Bears").unwrap(), &RENOWN_CREATURE),
        (Card::from_name("Bear Cub").unwrap(), &RENOWN_WATCHER),
    ]);
    let controller = Player::P0;
    let opponent = controller.other();
    let mut game = scenario(controller);
    let source = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "Jace, Wielder of Mysteries",
        Zone::Battlefield,
    );
    put(&mut game, controller, "Bear Cub", Zone::Battlefield);
    hit(&mut game, source, Target::Card(walker), true);
    hit(&mut game, source, Target::Player(opponent), false);
    assert!(game.state.stack.is_empty() && game.state.pending_triggers.is_empty());
    assert!(!game.object_view(source).renowned);

    let cards = game.hand_count(controller);
    // Player combat damage to the creature's own controller still qualifies.
    hit(&mut game, source, Target::Player(controller), true);
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);

    let before = game.snapshot();
    let mut blink = game.clone();
    blink.move_object(source, Zone::Exile);
    blink.move_object(source, Zone::Battlefield);
    settle(&mut blink);
    assert!(!blink.object_view(source).renowned);
    assert!(
        !blink
            .object_view(source)
            .dealt_combat_damage_this_incarnation
    );
    assert!(
        !blink.state.objects[source as usize]
            .incarnation_history
            .dealt_damage()
    );
    assert_eq!(blink.counter_count(source, CounterKind::PlusOne), 0);
    assert_eq!(blink.hand_count(controller), cards);

    let actor = game.actor().unwrap();
    let raw = Action::Pass;
    let index = game.legal_actions().iter().position(|a| *a == raw).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(&mut game, raw);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);

    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
    assert_eq!(game.hand_count(controller), cards + 1);
    assert!(game.keywords(source).contains(Keywords::VIGILANCE));
    for viewer in [controller, opponent] {
        let seen = game
            .observe(viewer)
            .objects
            .into_iter()
            .find(|row| row.id == source)
            .unwrap();
        assert!(seen.renowned);
        assert!(seen.dealt_combat_damage_this_incarnation);
    }
    assert!(
        game.state.objects[source as usize]
            .incarnation_history
            .dealt_damage()
    );

    game.pay_counters(source, &Counters::of(CounterKind::PlusOne, 1));
    game.change_controller(game.object_ref(source), opponent);
    hit(&mut game, source, Target::Player(controller), true);
    assert!(game.state.stack.is_empty() && game.state.pending_triggers.is_empty());
    assert!(game.object_view(source).renowned);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
}

#[test]
fn blocked_counter_placement_preserves_renown_and_unlocks_exact_mana_funding() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Grizzly Bears").unwrap(), &RENOWN_CREATURE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, opponent, "Solemnity", Zone::Battlefield);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    let can_cast = |game: &Game| {
        game.legal_actions().into_iter().any(|action| {
            matches!(
                action,
                Action::AnnounceCast { card } | Action::Cast { card, .. } if card == shock
            )
        })
    };
    assert!(!can_cast(&game));

    hit(&mut game, source, Target::Player(opponent), true);
    order_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
    assert!(game.object_view(source).renowned && can_cast(&game));

    game.move_object(source, Zone::Exile);
    assert!(!game.object_view(source).renowned && !can_cast(&game));
    game.move_object(source, Zone::Battlefield);
    assert!(!game.object_view(source).renowned);
}
