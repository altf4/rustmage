//! Aether Revolt's observer of spells successfully countered by your stack items.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledStackItemCounteredSpell,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};

const COUNTER_AND_COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SpellOfKindsTargetsPlayer {
            kinds: INSTANT_OR_SORCERY,
            relation: CastRelation::You,
        })),
        &[
            Instruction::CounterSpellAndCaptureForCopy,
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    INSTANT_OR_SORCERY,
                ))),
                minimum: 2,
                skip: 1,
            },
            Instruction::MayCopyCastSpellWithKeywords(Keywords::NONE),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_copy_offer_requires_a_successful_counter_and_samples_mastery_afterward() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Negate").unwrap(), &COUNTER_AND_COPY)]);
    let player = Player::P0;
    let opponent = player.other();
    for (caster, mastery, provider, expected_destination, offers_copy) in [
        (player, false, None, Zone::Graveyard, true),
        (opponent, true, Some("Rest in Peace"), Zone::Exile, true),
        (
            opponent,
            true,
            Some("Sphinx of the Final Word"),
            Zone::Stack,
            false,
        ),
        (opponent, false, None, Zone::Graveyard, false),
    ] {
        let mut game = scenario(caster);
        put(&mut game, player, "Divination", Zone::Graveyard);
        if mastery {
            put(&mut game, player, "Opt", Zone::Graveyard);
        }
        if let Some(provider) = provider {
            put(&mut game, opponent, provider, Zone::Battlefield);
        }
        let victim = put(&mut game, caster, "Shock", Zone::Hand);
        let counter = put(&mut game, player, "Negate", Zone::Hand);
        cast(&mut game, victim, Some(Target::Player(player)));
        if game.actor() != Some(player) {
            act(&mut game, Action::Pass);
        }
        cast(&mut game, counter, Some(Target::Spell(victim)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(victim).zone, expected_destination);
        assert_eq!(
            matches!(game.state.pending, Pending::EffectOptional { .. }),
            offers_copy
        );
        if !offers_copy {
            settle(&mut game);
            assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE);
            continue;
        }
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        assert!(decline.state.stack.is_empty());
        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(game.state.pending, Pending::Retarget { player });
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Player(opponent),
            },
        );
        act(&mut game, Action::FinishStackTargets);
        assert!(game.state.stack[0].is_copy);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, STARTING_LIFE);
        assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 2);
    }
}

#[test]
fn the_counter_targets_only_instant_or_sorcery_spells_actually_targeting_you() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Negate").unwrap(), &COUNTER_AND_COPY)]);
    let player = Player::P0;
    let opponent = player.other();
    for name in ["Shock", "Curse of Hospitality"] {
        let mut game = scenario(opponent);
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let miss = put(&mut game, opponent, name, Zone::Hand);
        let counter = put(&mut game, player, "Negate", Zone::Hand);
        let target = if name == "Shock" {
            Target::Card(creature)
        } else {
            Target::Player(player)
        };
        cast(&mut game, miss, Some(target));
        act(&mut game, Action::Pass);
        reject(&mut game, Action::AnnounceCast { card: counter });
    }
}

#[test]
fn countering_a_spell_triggers_only_its_countering_controller() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, opponent, "Shock", Zone::Hand);
    let counter = put(&mut game, player, "Negate", Zone::Hand);
    cast(&mut game, victim, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate_target(game: &mut Game, source: CardId, target: Target) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(game, Action::ChooseTarget { target });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn a_conditional_counter_uses_the_countering_controller_and_only_fires_when_unpaid() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, opponent, "Shock", Zone::Hand);
    let counter = put(&mut game, player, "Censor", Zone::Hand);
    cast(&mut game, victim, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(victim)));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(opponent));

    let mut paid = game.clone();
    choose(&mut paid, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    settle(&mut paid);
    assert_eq!(paid.state.players[player.index()].life, 18);
    assert_eq!(paid.state.players[opponent.index()].life, 20);

    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

#[test]
fn an_activated_counter_triggers_but_countering_an_ability_does_not() {
    const ABILITY_COUNTER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost::ZERO,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            program: &[Instruction::Counter],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    let source = Card::from_name("Mind Stone").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER), (source, &ABILITY_COUNTER)]);
    let player = Player::P0;
    let opponent = player.other();

    let mut game = scenario(opponent);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let source = spawn(&mut game, player, source, Zone::Battlefield);
    let victim = put(&mut game, opponent, "Shock", Zone::Hand);
    cast(&mut game, victim, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    activate_target(&mut game, source, Target::Spell(victim));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);

    let mut game = scenario(opponent);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let pyromancer = put(
        &mut game,
        opponent,
        "Prodigal Pyromancer",
        Zone::Battlefield,
    );
    let counter = put(&mut game, player, "Tale's End", Zone::Hand);
    activate_target(&mut game, pyromancer, Target::Player(player));
    let id = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Stack(id)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert!(game.object_view(pyromancer).tapped);
}

#[test]
fn an_uncounterable_spell_and_an_illegal_resolution_target_give_no_receipt() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();

    let mut game = scenario(opponent);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(
        &mut game,
        opponent,
        "Sphinx of the Final Word",
        Zone::Battlefield,
    );
    let victim = put(&mut game, opponent, "Shock", Zone::Hand);
    let counter = put(&mut game, player, "Negate", Zone::Hand);
    cast(&mut game, victim, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(victim)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 18);

    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let before = game.object_ref(creature);
    let murder = put(&mut game, player, "Murder", Zone::Hand);
    let blink = put(&mut game, opponent, "Cloudshift", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(creature)));
    act(&mut game, Action::Pass);
    cast(&mut game, blink, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(creature), before);
}

#[test]
fn a_bulk_counter_triggers_once_per_victim_spell_after_zone_replacements() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, opponent, "Shock", Zone::Hand);
    let progenitus = put(&mut game, opponent, "Progenitus", Zone::Hand);
    let counter = put(&mut game, player, "Glen Elendra's Answer", Zone::Hand);
    let activation = put(
        &mut game,
        opponent,
        "Prodigal Pyromancer",
        Zone::Battlefield,
    );

    cast(&mut game, progenitus, None);
    cast(&mut game, victim, Some(Target::Player(player)));
    activate_target(&mut game, activation, Target::Player(player));
    act(&mut game, Action::Pass);
    cast(&mut game, counter, None);
    pass_pair(&mut game);
    assert!(matches!(game.state.pending, Pending::OrderTriggers { .. }));
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(progenitus).zone, Zone::Library);
    assert_eq!(game.state.players[player.index()].life, 22);
}
