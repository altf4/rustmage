use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::CastNoncreatureSpellThisTurn,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 5,
                count: LibrarySelectionCount::DistinctNoncreatureSpellTypesThisTurn,
                filter: LibrarySelectionFilter::Any,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(5),
            destination: LibraryPickDestination::Hand,
            public: true,
            maximum_mana_value: None,
        })],
    }],
    ..CardRules::EMPTY
};

#[test]
fn committed_noncreature_types_exist_before_the_source_and_constrain_the_public_reveal() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p, "Gingerbrute", Zone::Hand);
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(
        game.state.players[p.index()]
            .turn_facts
            .noncreature_spell_kinds,
        0
    );
    let mut empty = game.clone();
    put(&mut empty, p, "Hill Giant", Zone::Battlefield);
    empty.begin_step(Step::End);
    empty.prepare_triggers();
    assert!(empty.state.stack.is_empty());
    let gear = put(&mut game, p, "Short Bow", Zone::Hand);
    cast(&mut game, gear, None);
    settle(&mut game);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(p.other())));
    settle(&mut game);
    let facts = game.state.players[p.index()]
        .turn_facts
        .noncreature_spell_kinds;
    assert_eq!(
        facts,
        Card::Shock.kind_mask() | Card::from_name("Short Bow").unwrap().kind_mask()
    );
    assert_eq!(
        game.state.players[p.other().index()]
            .turn_facts
            .noncreature_spell_kinds,
        0
    );
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let cards = ["Forest", "Grizzly Bears", "Opt", "Gingerbrute", "Short Bow"]
        .map(|name| put(&mut game, p, name, Zone::Library));
    game.begin_step(Step::End);
    game.prepare_triggers();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let reveal = game.observe(p.other()).library_selection.unwrap();
    assert!(reveal.public);
    assert_eq!(reveal.remaining.len(), 5);
    reject(&mut game, Action::SelectLibrary { card: cards[1] });
    act(&mut game, Action::SelectLibrary { card: cards[3] });
    reject(&mut game, Action::SelectLibrary { card: cards[4] });
    let saved = game.snapshot();
    let mut alternate = game.clone();
    act(&mut alternate, Action::FinishLibrarySelection);
    assert_eq!(alternate.object_view(cards[2]).zone, Zone::Library);
    alternate.restore(&saved).unwrap();
    act(&mut alternate, Action::SelectLibrary { card: cards[2] });
    act(&mut alternate, Action::FinishLibrarySelection);
    assert_eq!(alternate.object_view(cards[3]).zone, Zone::Hand);
    assert_eq!(alternate.object_view(cards[2]).zone, Zone::Hand);
    assert_eq!(alternate.object_view(cards[4]).zone, Zone::Library);
    alternate.begin_turn();
    assert_eq!(
        alternate.state.players[p.index()]
            .turn_facts
            .noncreature_spell_kinds,
        0
    );
}
