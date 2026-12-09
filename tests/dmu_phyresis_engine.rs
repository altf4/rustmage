use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const PHYRESIS_BASE: BaseStatSetter = BaseStatSetter {
    power: Some(5),
    toughness: Some(5),
    own_turn: false,
    condition: Some(StatValue::AtLeast {
        value: &StatValue::SourceCounters(CounterKind::Phyresis),
        minimum: 4,
    }),
};

const CHANGED_BY_PHYRESIS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: false,
            nontoken: false,
            subtype: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Phyresis,
                amount: 1,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Phyresis),
                minimum: 7,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Skip(1),
            Instruction::Scry(1),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceCounterCreature {
                own_turn: false,
                kind: CounterKind::Phyresis,
                minimum: 4,
                form: SourceCreatureForm::AddCreature,
                subtypes: &["Phyrexian"],
                keywords: Keywords::NONE,
            },
            StaticAbilityFragment::BaseStatSetter(0, PHYRESIS_BASE),
        ],
    }],
    extras: &CardExtras {
        base_stat_setter: Some(PHYRESIS_BASE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn sparse_phyresis_counters_follow_exact_live_and_departed_sources() {
    let vehicle = Card::from_name("Unidentified Hovership").unwrap();
    let _rules = fixture_rules::activate(&[(vehicle, &CHANGED_BY_PHYRESIS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, vehicle, Zone::Battlefield);
    let creature = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    game.add_counter(source, CounterKind::Phyresis, 3);
    assert_eq!(game.current_kinds(source) & 17, 16);
    game.add_counter(source, CounterKind::Phyresis, 1);
    assert_eq!(game.current_kinds(source) & 17, 17);
    assert_eq!(stats(&game, source), (5, 5));
    assert!(game.has_subtype(source, "Vehicle"));
    assert!(game.has_subtype(source, "Phyrexian"));
    game.add_counter(source, CounterKind::Phyresis, 2);

    game.move_object(creature, Zone::Graveyard);
    game.prepare_triggers();
    let library_count = game.state.players[player.index()].library.len();
    let mut left = game.clone();
    left.move_object(source, Zone::Hand);
    act(&mut left, Action::Pass);
    act(&mut left, Action::Pass);
    assert!(matches!(left.state.pending, Pending::EffectLibrary { .. }));
    assert_eq!(left.counter_count(source, CounterKind::Phyresis), 0);
    assert_eq!(
        left.state.players[player.index()].library.len(),
        library_count
    );

    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Phyresis), 7);
    assert_eq!(
        game.state.players[player.index()].library.len(),
        library_count - 1
    );
}
