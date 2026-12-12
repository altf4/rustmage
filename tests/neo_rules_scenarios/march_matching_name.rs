//! March of Burgeoning Life binds a strict mana value and searches by the creature's rules name.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const MARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueLessThanX {
            base: &TargetRule::Creature,
            x: None,
        })),
        &[Instruction::SearchCreatureWithTargetName(SearchSpec {
            filter: SearchFilter::Creature,
            maximum: 1,
            destination: SearchDestination::Battlefield,
            tapped: true,
            reveal: false,
        })],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn strict_x_enforces_the_smallest_legal_cost_and_the_search_uses_the_current_name() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &MARCH)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    let target = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let old_name = put(&mut game, p, "Bear Cub", Zone::Library);
    let found = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let enemy = put(&mut game, p.other(), "Grizzly Bears", Zone::Library);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.state.players[p.index()].mana[5] = 4;
    act(&mut game, Action::AnnounceCast { card: spell });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 3,
            maximum: 4
        }]
    );
    reject(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::ChooseX { value: 4 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(large),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);
    let exact = game.object_ref(target);
    let mut invalid = game.clone();
    invalid.apply_temporary_copy(
        exact,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    assert_eq!(invalid.object_mana_value(target), 4);
    settle(&mut invalid);
    assert_eq!(invalid.object_view(found).zone, Zone::Library);
    game.apply_temporary_copy(
        exact,
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(p.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: old_name });
    reject(&mut game, Action::ChooseSearch { card: enemy });
    let snap = game.snapshot();
    let mut declined = game.clone();
    act(&mut declined, Action::FinishSearch);
    settle(&mut declined);
    assert_eq!(declined.object_view(found).zone, Zone::Library);
    let action = Action::ChooseSearch { card: found };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(found).zone, Zone::Battlefield);
    assert!(game.object_view(found).tapped);
    game.restore(&snap).unwrap();
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseSearch { card: found })
    );
}
