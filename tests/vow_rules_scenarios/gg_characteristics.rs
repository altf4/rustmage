use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OTHER: CreatureFilter = CreatureFilter {
    relation: 0,
    other: true,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};
const HUNTER: CardRules = CardRules {
    effect: Effect::Creature(1, 12),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::GreatestFilteredCreatureToughness(OTHER),
        )],
    }],
    ..CardRules::EMPTY
};
const UNCOMMON_KEYWORDS: CardRules = CardRules {
    effect: Effect::Creature(6, 2),
    keywords: Keywords::FLYING.union(Keywords::HEXPROOF_MONOCOLORED),
    ..CardRules::EMPTY
};
const OTHER_KEYWORDS: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING
        .union(Keywords::REACH)
        .union(Keywords::HEXPROOF_INSTANTS),
    ..CardRules::EMPTY
};
const COUNT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::DistinctControlledCreatureKeywordFamilies(&[
                Keywords::FLYING,
                Keywords::REACH,
                Keywords::HASTE,
                Keywords::HEXPROOF_ABILITIES,
            ]),
        )],
    ),
    ..CardRules::EMPTY
};
const THRESHOLD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::ToughnessAtLeast(5),
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
const MILL_RESULT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(1)),
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::MilledCardKinds {
                    any: 2,
                    excluded: 0,
                },
            ),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MilledCardKinds {
                    any: 0,
                    excluded: 1 | 2,
                },
                minimum: 1,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
fn fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &HUNTER),
        (Card::from_name("Hill Giant").unwrap(), &UNCOMMON_KEYWORDS),
        (Card::from_name("Grizzly Bears").unwrap(), &OTHER_KEYWORDS),
        (Card::from_name("Shock").unwrap(), &COUNT),
        (Card::from_name("Unsummon").unwrap(), &THRESHOLD),
        (Card::from_name("Opt").unwrap(), &MILL_RESULT),
    ])
}
fn spell(g: &mut Game, name: &str, target: Option<CardId>) {
    let p = g.state.active;
    let id = put(g, p, name, Zone::Hand);
    cast(g, id, target.map(Target::Card));
    settle(g);
}
#[test]
fn filtered_toughness_postcounter_threshold_and_distinct_keyword_families_use_current_creatures() {
    let _r = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let b = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let life = g.state.players[p.index()].life;
    spell(&mut g, "Bear Cub", None);
    assert_eq!(g.state.players[p.index()].life, life + 4);
    spell(&mut g, "Shock", None);
    assert_eq!(g.state.players[p.index()].life, life + 7);
    spell(&mut g, "Unsummon", Some(a));
    assert_eq!(g.state.players[p.index()].life, life + 7);
    spell(&mut g, "Unsummon", Some(b));
    assert_eq!(g.state.players[p.index()].life, life + 8);
}
#[test]
fn exact_mill_result_classifies_land_other_and_no_card() {
    let _r = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].library.clear();
    let life = g.state.players[p.index()].life;
    spell(&mut g, "Opt", None);
    assert_eq!(g.state.players[p.index()].life, life);
    put(&mut g, p, "Forest", Zone::Library);
    spell(&mut g, "Opt", None);
    assert_eq!(g.state.players[p.index()].life, life + 1);
    put(&mut g, p, "Shock", Zone::Library);
    spell(&mut g, "Opt", None);
    assert_eq!(g.state.players[p.index()].life, life + 3);
}
#[test]
fn basic_lands_with_no_land_types_remain_eligible_and_typed_nonbasics_exclude_matches() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wastes = put(&mut g, p, "Wastes", Zone::Library);
    let forest = put(&mut g, p, "Forest", Zone::Library);
    let swamp = put(&mut g, p, "Swamp", Zone::Library);
    let island = put(&mut g, p, "Island", Zone::Library);
    put(&mut g, p, "Wastes", Zone::Battlefield);
    put(&mut g, p, "Overgrown Tomb", Zone::Battlefield);
    put(&mut g, p.other(), "Island", Zone::Battlefield);
    let eligible =
        |id| g.card_search_filter_matches(SearchFilter::BasicLandWithoutControlledLandType, p, id);
    assert!(eligible(wastes) && eligible(island));
    assert!(!eligible(forest) && !eligible(swamp));
}
