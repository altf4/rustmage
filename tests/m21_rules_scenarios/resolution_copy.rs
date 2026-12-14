//! Exact copiable target values within a multi-mode resolution.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CREATURE: TargetSpec = TargetSpec::one(TargetRule::creature_you_control());
const BOUNCE: TargetSpec = TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: true,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
const SPELL: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return the permanent",
            targets: TargetPlan::Single(BOUNCE),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Copy the creature",
            targets: TargetPlan::Single(CREATURE),
            program: &[Instruction::CreateCopyTokenFromTargetWithLki],
        },
        SpellMode {
            text: "Return a permanent and copy a creature",
            targets: TargetPlan::Groups(&[BOUNCE, CREATURE]),
            program: &[
                Instruction::ReturnToHand,
                Instruction::SelectGroup(1),
                Instruction::CreateCopyTokenFromTargetWithLki,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};

fn announce_modes(game: &mut Game, spell: CardId, mode: u16, cards: &[CardId]) {
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseMode { mode });
    for &card in cards {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    pay(game);
}

fn tokens(game: &Game) -> Vec<ObjectView> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.zone == Zone::Battlefield)
        .map(|(id, _)| game.object_view(id as CardId))
        .filter(ObjectView::is_token)
        .collect()
}

#[test]
fn one_creature_targeted_by_both_modes_is_copied_after_returning_to_hand() {
    let definition = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let body = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let exact = game.object_ref(body);
    let recipe = CopyRecipe::new(Card::HillGiant);
    game.apply_temporary_copy(exact, recipe, CopyDeadline::EndOfTurn);
    game.add_counter(body, CounterKind::PlusOne, 2);
    game.state.objects[body as usize].tapped = true;
    let spell = spawn(&mut game, player, definition, Zone::Hand);
    announce_modes(&mut game, spell, 2, &[body, body]);

    act(&mut game, Action::Pass);
    let snapshot = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&snapshot).unwrap();
    assert_eq!(indexed.snapshot(), snapshot);

    assert_eq!(game.object_view(body).zone, Zone::Hand);
    assert_eq!(
        game.object_view(body).card,
        Card::from_name("Bear Cub").unwrap()
    );
    assert_ne!(game.object_ref(body), exact);
    let tokens = tokens(&game);
    assert_eq!(tokens.len(), 1);
    let token = &tokens[0];
    assert_eq!(token.card, Card::HillGiant);
    assert_eq!((token.power, token.toughness), (3, 3));
    assert!(!token.tapped);
    assert_eq!(token.counters.get(CounterKind::PlusOne), 0);
}

#[test]
fn bounced_objects_do_not_supply_lki_for_an_illegal_copy_group() {
    let definition = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let returned = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let copied = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut game, player, definition, Zone::Hand);
    announce_modes(&mut game, spell, 2, &[returned, copied]);
    let original = game.object_ref(copied);
    let mut blinked = game.clone();
    blinked.move_object(copied, Zone::Exile);
    blinked.move_object(copied, Zone::Battlefield);
    assert_ne!(blinked.object_ref(copied), original);
    settle(&mut blinked);
    assert_eq!(blinked.object_view(returned).zone, Zone::Hand);
    assert!(tokens(&blinked).is_empty());

    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Hand);
    assert_eq!(game.object_view(copied).zone, Zone::Battlefield);
    let tokens = tokens(&game);
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].card, Card::GrizzlyBears);
}
