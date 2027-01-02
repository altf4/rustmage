//! Exact departure counters and non-targeted return choices across graveyards.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EITHER_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseGraveyardReturnFromEither],
    ),
    ..CardRules::EMPTY
};

const OWN_GRAVEYARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseGraveyardReturnCount(AmountValue::Fixed(
            1,
        ))],
    ),
    ..CardRules::EMPTY
};

const COUNTER_DEPARTURE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subject: DepartureSubject::SelfOrOtherMatching,
            counters: DepartureCounters::Any,
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        program: &[Instruction::PutSavedCounters {
            from: TriggerObject::Event,
            subject: Subject::Targets,
        }],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn mandatory_untargeted_return_chooses_either_graveyard_and_stages_the_new_controller() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &EITHER_GRAVEYARD),
        (Card::Divination, &OWN_GRAVEYARD),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let yours = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let theirs = put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
    let noncreature = put(&mut game, opponent, "Shock", Zone::Graveyard);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    let own_spell = put(&mut game, player, "Divination", Zone::Hand);
    let select = |card| Action::SelectGraveyardReturn {
        object: game.object_ref(card),
    };
    let own_return = select(yours);
    let opposing_return = select(theirs);
    let invalid = select(noncreature);

    let mut own_only = game.clone();
    cast(&mut own_only, own_spell, None);
    pass_pair(&mut own_only);
    reject(&mut own_only, opposing_return.clone());
    act(&mut own_only, own_return.clone());
    settle(&mut own_only);
    assert_eq!(own_only.object_view(yours).zone, Zone::Battlefield);

    let mut empty = game.clone();
    for card in [yours, theirs] {
        empty.move_object(card, Zone::Exile);
    }
    cast(&mut empty, spell, None);
    settle(&mut empty);
    assert_eq!(empty.object_view(spell).zone, Zone::Graveyard);

    cast(&mut game, spell, None);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(player));
    assert!(game.observe(opponent).actions.is_empty());
    reject(&mut game, invalid);
    reject(&mut game, Action::FinishGraveyardReturn);

    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| *action == opposing_return)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, opposing_return);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    act(&mut indexed, own_return);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(theirs).zone, Zone::Graveyard);

    settle(&mut game);
    let creature = game.object_view(theirs);
    assert_eq!(creature.zone, Zone::Battlefield);
    assert_eq!(creature.owner, opponent);
    assert_eq!(creature.controller, player);
    assert_eq!(game.object_view(yours).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 19);
}

const CREATURE_OR_LAND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseGraveyardPermanentReturnAtMost {
            kinds: CREATURE_KIND | LAND_KIND,
            amount: AmountValue::Fixed(4),
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn mandatory_graveyard_returns_skip_prohibited_entries() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &EITHER_GRAVEYARD),
        (Card::Divination, &CREATURE_OR_LAND),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    for provider in [
        "Soulless Jailer",
        "Grafdigger's Cage",
        "Weathered Runestone",
        "Kunoros, Hound of Athreos",
    ] {
        let mut game = scenario(player);
        put(&mut game, opponent, provider, Zone::Battlefield);
        let own = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let other = put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        let creatures = [own, other].map(|card| game.object_ref(card));
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::Priority, "{provider}");
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        assert!(game.observe(player).effect_choice.is_none());

        let mixed = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, mixed, None);
        pass_pair(&mut game);
        if provider == "Soulless Jailer" {
            assert_eq!(game.state.pending, Pending::Priority);
            assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        } else {
            let object = game.object_ref(land);
            assert_eq!(game.state.pending, Pending::EffectChoice { player });
            assert_eq!(
                game.observe(player).effect_choice.unwrap().candidates,
                [object]
            );
            reject(
                &mut game,
                Action::SelectGraveyardReturn {
                    object: creatures[0],
                },
            );
            reject(&mut game, Action::FinishGraveyardReturn);
            act(&mut game, Action::SelectGraveyardReturn { object });
            settle(&mut game);
            assert_eq!(game.object_view(land).zone, Zone::Battlefield);
        }
        for object in creatures {
            assert_eq!(game.object_ref(object.card), object);
            assert_eq!(game.object_view(object.card).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn graveyard_return_ignores_a_suppressed_prohibition_and_applies_replacements_after_selection() {
    const HASTE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::CaptureEntryResult,
                Instruction::ChooseGraveyardReturnFromEither,
                Instruction::GrantEntryResultKeywords {
                    keywords: Keywords::HASTE,
                    permanent: false,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Divination, &HASTE)]);
    let player = Player::P1;
    let other = player.other();
    for replace in [false, true] {
        let mut game = scenario(player);
        let jailer = put(&mut game, other, "Soulless Jailer", Zone::Battlefield);
        let source = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.remove_abilities_exact(
            &[game.object_ref(jailer)],
            game.object_ref(source),
            player,
            AnimationDuration::Permanent,
        );
        if replace {
            put(&mut game, other, "Containment Priest", Zone::Battlefield);
        }
        let card = put(&mut game, other, "Hill Giant", Zone::Graveyard);
        let object = game.object_ref(card);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        reject(&mut game, Action::FinishGraveyardReturn);
        act(&mut game, Action::SelectGraveyardReturn { object });
        settle(&mut game);
        let returned = game.object_view(card);
        if replace {
            assert_eq!(returned.zone, Zone::Exile);
        } else {
            assert_eq!(returned.zone, Zone::Battlefield);
            assert_eq!((returned.owner, returned.controller), (other, player));
        }
        assert_eq!(returned.keywords.contains(Keywords::HASTE), !replace);
        assert!(!game.keywords(source).contains(Keywords::HASTE));
    }
}

#[test]
fn graveyard_choices_share_prohibition_checks_across_cards_of_the_same_kinds() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CREATURE_OR_LAND)]);
    let player = Player::P0;
    for width in [16, 192] {
        let mut game = scenario(player);
        let mut expected = Vec::new();
        for _ in 0..width {
            put(
                &mut game,
                player.other(),
                "Grafdigger's Cage",
                Zone::Battlefield,
            );
            put(&mut game, player, "Bear Cub", Zone::Graveyard);
            let land = put(&mut game, player, "Forest", Zone::Graveyard);
            expected.push(game.object_ref(land));
        }
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        Game::limit_next_legality_check(64 * game.state.objects.len());
        let choices = game
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::SelectGraveyardReturn { object } => Some(object),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(choices, expected);
    }
}

#[test]
fn exact_departing_source_uses_the_shared_counter_gate_even_when_noncreature() {
    let fixture = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &COUNTER_DEPARTURE)]);
    let player = Player::P1;
    let mut base = scenario(player);
    let source = spawn(&mut base, player, fixture, Zone::Battlefield);
    let receiver = put(&mut base, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut base, player, "Disenchant", Zone::Hand);
    assert!(!base.object_view(source).is_creature());
    let mut counterless = base.clone();
    cast(&mut counterless, spell, Some(Target::Card(source)));
    pass_pair(&mut counterless);
    assert_eq!(counterless.object_view(source).zone, Zone::Graveyard);
    assert!(counterless.state.stack.is_empty());
    assert_eq!(counterless.state.pending, Pending::Priority);

    base.add_counter(source, CounterKind::PlusOne, 2);
    base.add_counter(source, CounterKind::Flying, 1);
    cast(&mut base, spell, Some(Target::Card(source)));
    pass_pair(&mut base);
    act(
        &mut base,
        Action::ChooseTarget {
            target: Target::Card(receiver),
        },
    );
    settle(&mut base);
    assert_eq!(base.object_view(source).zone, Zone::Graveyard);
    assert_eq!(base.counter_count(receiver, CounterKind::PlusOne), 2);
    assert_eq!(base.counter_count(receiver, CounterKind::Flying), 1);
}
