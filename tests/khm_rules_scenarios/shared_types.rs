use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GROUP: StatValue = StatValue::LargestControlledCreatureTypeGroup;
const KIN: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::CHANGELING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::Expression {
                value: GROUP,
                minimum: Some(3),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::Scry(1),
        ],
    }],
    ..CardRules::EMPTY
};
const SAGE: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Lose life",
                targets: TargetPlan::NONE,
                program: &[Instruction::LoseLifeScaled(
                    PlayerSet::Opponent,
                    AmountValue::Stat(GROUP),
                )],
            },
            SpellMode {
                text: "Gain life",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLifeScaled(
                    PlayerSet::Controller,
                    AmountValue::Stat(GROUP),
                )],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
const BODY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    ..CardRules::EMPTY
};
const CHANGE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ChangeCreatureTypesUntilEndTurn {
            subject: Subject::Targets,
            types: &["Camel"],
            additional: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn respond(game: &mut Game, player: Player, spell: &str, target: CardId) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    let card = put(game, player, spell, Zone::Hand);
    cast(game, card, Some(Target::Card(target)));
    passes(game);
}
fn replay(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}
fn scry(game: &mut Game, player: Player) {
    assert_eq!(game.state.pending, Pending::EffectLibrary { player });
    assert!(game.observe(player.other()).library_choice.is_none());
    let top = *game.state.players[player.index()].library.last().unwrap();
    replay(
        game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.state.players[player.index()].library[0], top);
}

#[test]
fn the_changeling_checks_three_creatures_with_one_common_type_at_entry_and_resolution() {
    let kin = named("Mutable Explorer");
    let _rules = fixture_rules::activate(&[(kin, &KIN), (named("Opt"), &CHANGE)]);
    let p = Player::P1;
    for bears in 1..=3 {
        let mut base = scenario(p);
        let one = put(&mut base, p, "Grizzly Bears", Zone::Battlefield);
        for _ in 1..bears {
            put(&mut base, p, "Bear Cub", Zone::Battlefield);
        }
        put(&mut base, p, "Hill Giant", Zone::Battlefield);
        put(&mut base, p.other(), "Bear Cub", Zone::Battlefield);
        let source = spawn(&mut base, p, kin, Zone::Hand);
        cast(&mut base, source, None);
        passes(&mut base);
        if bears == 1 {
            assert!(base.state.stack.is_empty());
            assert_eq!(base.counter_count(source, CounterKind::PlusOne), 0);
            continue;
        }
        assert_eq!(base.state.stack.len(), 1);
        let mut reshaped = base.clone();
        respond(&mut reshaped, p.other(), "Opt", one);
        assert!(reshaped.has_subtype(one, "Camel"));
        assert!(!reshaped.has_subtype(one, "Bear"));
        passes(&mut reshaped);
        if bears == 2 {
            assert_eq!(reshaped.state.pending, Pending::Priority);
            assert_eq!(reshaped.counter_count(source, CounterKind::PlusOne), 0);
        } else {
            assert_eq!(reshaped.counter_count(source, CounterKind::PlusOne), 1);
            scry(&mut reshaped, p);
        }
        let mut departed = base.clone();
        respond(&mut departed, p.other(), "Unsummon", source);
        assert_eq!(departed.object_view(source).zone, Zone::Hand);
        passes(&mut departed);
        if bears == 2 {
            assert_eq!(departed.state.pending, Pending::Priority);
        } else {
            scry(&mut departed, p);
        }
        assert_eq!(departed.counter_count(source, CounterKind::PlusOne), 0);
        passes(&mut base);
        assert_eq!(base.counter_count(source, CounterKind::PlusOne), 1);
        scry(&mut base, p);
    }
}

#[test]
fn the_public_mode_uses_the_largest_single_type_group_when_the_trigger_resolves() {
    let sage = named("Twilight Diviner"); // Elf Cleric
    let pathwarden = named("Tajuru Pathwarden"); // Elf Warrior Ally
    let samut = named("Samut, the Driving Force"); // Human Warrior Cleric
    let _rules = fixture_rules::activate(&[
        (sage, &SAGE),
        (pathwarden, &BODY),
        (samut, &BODY),
        (named("Opt"), &CHANGE),
    ]);
    let p = Player::P0;
    for shifter_present in [false, true] {
        let mut base = scenario(p);
        spawn(&mut base, p, pathwarden, Zone::Battlefield);
        spawn(&mut base, p, samut, Zone::Battlefield);
        spawn(&mut base, p.other(), samut, Zone::Battlefield);
        let shifter =
            shifter_present.then(|| put(&mut base, p, "Mutable Explorer", Zone::Battlefield));
        let source = spawn(&mut base, p, sage, Zone::Hand);
        cast(&mut base, source, None);
        passes(&mut base);
        for mode in 0..=1 {
            let mut chosen = base.clone();
            replay(&mut chosen, Action::ChooseMode { mode });
            let packet = chosen.observe(p.other()).stack.last().unwrap().clone();
            assert_eq!(packet.mode, Some(mode));
            let mut outcomes = vec![(chosen.clone(), 2 + i128::from(shifter_present))];
            if let Some(shifter) = shifter {
                let mut changed = chosen.clone();
                respond(&mut changed, p.other(), "Opt", shifter);
                assert!(changed.has_subtype(shifter, "Camel"));
                outcomes.push((changed, 2));
                respond(&mut chosen, p.other(), "Unsummon", source);
                assert_eq!(chosen.object_view(source).zone, Zone::Hand);
                outcomes.push((chosen, 3));
            }
            for (mut game, value) in outcomes {
                settle(&mut game);
                assert_eq!(
                    game.state.players[p.index()].life,
                    if mode == 0 { 20 } else { 20 + value }
                );
                assert_eq!(
                    game.state.players[p.other().index()].life,
                    if mode == 0 { 20 - value } else { 20 }
                );
            }
        }
    }
}
