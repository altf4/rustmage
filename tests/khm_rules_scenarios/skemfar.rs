use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            subtypes: &["Elf", "Berserker"],
            relation: CastRelation::You,
            subject: DepartureSubject::Other,
            nontoken: true,
            ..DepartureRule::DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1), Instruction::lose_life(1)],
    }],
    ..CardRules::EMPTY
};
const WIPE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DestroyNonlandsAtMostManaValue(
            AmountValue::Fixed(10),
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_departing_observer_counts_each_other_matching_nontoken_permanent_once() {
    let source_card = Card::from_name("Tajuru Pathwarden").unwrap();
    let _rules = fixture_rules::activate(&[(source_card, &WATCHER), (Card::Divination, &WIPE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, source_card, Zone::Battlefield);
    let original = game.object_ref(source);
    assert!(game.has_subtype(source, "Elf"));
    let berserker = put(&mut game, p, "Axgard Cavalry", Zone::Battlefield);
    let kindred = put(&mut game, p.other(), "Firdoch Core", Zone::Battlefield);
    game.change_controller(game.object_ref(kindred), p);
    let kindred_view = game.object_view(kindred);
    assert!(!kindred_view.is_creature());
    assert!(kindred_view.has_subtype("Elf") && kindred_view.has_subtype("Berserker"));
    put(&mut game, p.other(), "Llanowar Elves", Zone::Battlefield);
    put(&mut game, p, "Grizzly Bears", Zone::Battlefield);

    let elf = put(&mut game, p, "Dwynen's Elite", Zone::Hand);
    cast(&mut game, elf, None);
    settle(&mut game);
    assert!(
        game.state
            .objects
            .iter()
            .enumerate()
            .any(|(index, object)| {
                object.zone == Zone::Battlefield
                    && game.object_view(index as CardId).is_token()
                    && game.has_subtype(index as CardId, "Elf")
            })
    );
    let expected = [elf, berserker, kindred].map(|id| game.object_ref(id));
    let mut replaced = game.clone();
    put(&mut replaced, p, "Rest in Peace", Zone::Battlefield);
    let removal = put(&mut replaced, p, "Murder", Zone::Hand);
    cast(&mut replaced, removal, Some(Target::Card(elf)));
    settle(&mut replaced);
    assert_eq!(replaced.object_view(elf).zone, Zone::Exile);
    assert_eq!(replaced.state.players[p.index()].life, 20);
    assert_eq!(replaced.hand_count(p), 0);

    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(p.other(), game.revision(), index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::Pass);
    assert_eq!(indexed.snapshot(), game.snapshot());

    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), expected.len());
    for reference in expected {
        assert_eq!(
            game.state
                .stack
                .iter()
                .filter(|packet| {
                    packet
                        .source
                        .is_some_and(|source| source.object == original)
                        && packet.controller == p
                        && packet
                            .event_object
                            .as_ref()
                            .is_some_and(|event| event.object == reference)
                })
                .count(),
            1
        );
    }
    settle(&mut game);
    assert_eq!(game.hand_count(p), 3);
    assert_eq!(game.state.players[p.index()].life, 17);
    assert_eq!(game.hand_count(p.other()), 0);
    assert_eq!(game.state.players[p.other().index()].life, 20);
}
