use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DEMON: Card = Card(5671);
const DEMON_RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    deck_limit: None,
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};

const ENTRANT: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersFromOrCastFromYourGraveyard,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileBattlefieldSourceOrSkip(1),
            Instruction::CreateTokens {
                token: DEMON,
                amount: 1,
                tapped: false,
            },
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfGraveyardCastIf(
            StatValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};

const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Spell), &[Instruction::Counter]),
    ..CardRules::EMPTY
};

fn demons(game: &Game) -> Vec<CardId> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter_map(|(index, object)| {
            (object.zone == Zone::Battlefield && object.card == DEMON && object.is_token())
                .then_some(index as CardId)
        })
        .collect()
}

#[test]
fn direct_own_graveyard_entry_exiles_only_the_triggering_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ENTRANT), (DEMON, &DEMON_RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
    let movement = game.entry_move(card, Zone::Battlefield, false);
    let mut foreign = game.clone();
    let mut movement_for_opponent = movement.clone();
    movement_for_opponent.controller = player.other();
    foreign.stage_entries(vec![movement_for_opponent], None);
    foreign.prepare_triggers();
    assert!(foreign.state.stack.is_empty());
    assert_eq!(foreign.object_view(card).controller, player.other());

    game.stage_entries(vec![movement], None);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let initial_entrant = game.object_ref(card);
    let mut replaced_incarnation = game.clone();
    replaced_incarnation.move_object(card, Zone::Exile);
    replaced_incarnation.move_object(card, Zone::Battlefield);
    assert_ne!(replaced_incarnation.object_ref(card), initial_entrant);
    settle(&mut replaced_incarnation);
    assert_eq!(
        replaced_incarnation.object_view(card).zone,
        Zone::Battlefield
    );
    assert!(demons(&replaced_incarnation).is_empty());

    let checkpoint = game.snapshot();
    let pass = Action::Pass;
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, pass.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, pass);
    assert_eq!(game.snapshot(), indexed.snapshot());

    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    let tokens = demons(&game);
    assert_eq!(tokens.len(), 1);
    assert_eq!(stats(&game, tokens[0]), (5, 5));
    assert_eq!(game.object_view(tokens[0]).controller, player);
}

#[test]
fn the_exact_cast_receipt_qualifies_and_earlier_casts_do_not() {
    let counter = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ENTRANT),
        (DEMON, &DEMON_RULES),
        (counter, &COUNTER),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let card = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card });
    pay(&mut game);

    let mut countered = game.clone();
    let counterspell = spawn(&mut countered, player, counter, Zone::Hand);
    cast(&mut countered, counterspell, Some(Target::Spell(card)));
    settle(&mut countered);
    assert_eq!(countered.object_view(card).zone, Zone::Graveyard);
    countered.move_object(card, Zone::Exile);
    countered.move_object(card, Zone::Battlefield);
    countered.prepare_triggers();
    assert!(countered.state.stack.is_empty());
    assert!(demons(&countered).is_empty());

    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    assert_eq!(demons(&game).len(), 1);
}
