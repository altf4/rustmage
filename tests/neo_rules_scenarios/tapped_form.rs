use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TAPPED: StatValue = StatValue::Not(&StatValue::SourceUntapped);
const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(1),
    toughness: Some(1),
    own_turn: false,
    condition: Some(TAPPED),
};
const FORM: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceTappedCreatureTypes(&["Human", "Citizen"]),
            StaticAbilityFragment::BaseStatSetter(0, BASE),
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: TAPPED,
                keywords: Keywords::CANT_BE_BLOCKED,
            },
        ],
    }],
    extras: &CardExtras {
        base_stat_setter: Some(BASE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const LATER_FORM: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::SetCreatureTypes {
                subject: Subject::Targets,
                types: &["Frog"],
            },
            Instruction::SetBaseStatsPermanent {
                subject: Subject::Targets,
                power: Some(5),
                toughness: Some(4),
            },
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn attacking_changes_tapped_form_with_the_original_timestamp_and_untapping_keeps_it_attacking() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(bear, &FORM), (Card::Divination, &LATER_FORM)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, bear, Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.add_counter(source, CounterKind::PlusOne, 1);
    assert!(g.has_subtype(source, "Bear"));
    assert_eq!(stats(&g, source), (4, 5));
    let mut later = g.clone();
    let spell = put(&mut later, p, "Divination", Zone::Hand);
    cast(&mut later, spell, Some(Target::Card(source)));
    settle(&mut later);
    let mut vigilant = g.clone();
    vigilant.state.objects[source as usize].gained_keywords = Keywords::VIGILANCE;
    for game in [&mut g, &mut later, &mut vigilant] {
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(game, Action::Attack { card: source });
        act(game, Action::FinishAttackers);
    }
    assert!(g.has_subtype(source, "Human") && g.has_subtype(source, "Citizen"));
    assert!(!g.has_subtype(source, "Bear"));
    assert_eq!(stats(&g, source), (2, 2));
    assert!(!g.can_block_pair(blocker, source));
    assert!(vigilant.has_subtype(source, "Bear") && !vigilant.has_subtype(source, "Citizen"));
    assert!(vigilant.can_block_pair(blocker, source));
    assert!(later.has_subtype(source, "Frog") && !later.has_subtype(source, "Human"));
    assert_eq!(stats(&later, source), (6, 5));
    assert!(!later.can_block_pair(blocker, source));
    let before = g.snapshot();
    g.state.objects[source as usize].tapped = false;
    assert!(g.has_subtype(source, "Bear"));
    assert!(g.state.attackers.iter().any(|a| a.card == source));
    assert!(g.can_block_pair(blocker, source));
    g.restore(&before).unwrap();
    assert!(!g.can_block_pair(blocker, source));
}
