//! Restrict the remembered library-exile batch to actual artifact entries.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const LOYALTY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(-8),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(10),
                result: LibraryExile::Remember,
            },
            Instruction::PutFilteredRememberedExiledPermanentsOntoBattlefield(MilledFilter::Kinds(
                16,
            )),
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn tezzeret_ultimate_enters_only_artifact_cards_from_the_exact_top_ten_exiles() {
    let walker = "Ajani, Strength of the Pride";
    let _rules = fixture_rules::activate(&[(Card::from_name(walker).unwrap(), &LOYALTY)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, walker, Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 8);
    let unrelated = put(&mut game, player, "Steel Overseer", Zone::Exile);
    let opposing_exile = put(&mut game, player.other(), "Gingerbrute", Zone::Exile);
    let below = put(&mut game, player, "Gingerbrute", Zone::Library);
    let artifact_land = put(&mut game, player, "Treasure Vault", Zone::Library);
    let artifact_creature = put(&mut game, player, "Steel Overseer", Zone::Library);
    let creature = put(&mut game, player, "Bear Cub", Zone::Library);
    let spell = put(&mut game, player, "Shock", Zone::Library);
    let basic_lands: Vec<_> = (0..6)
        .map(|_| put(&mut game, player, "Forest", Zone::Library))
        .collect();

    let available = game.legal_actions();
    let (index, action) = available
        .iter()
        .enumerate()
        .find(|(_, action)| {
            matches!(
                action,
                Action::AnnounceActivate { card, ability: 0, .. }
                    | Action::Activate { card, ability: 0, .. } if *card == source
            )
        })
        .unwrap();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    for world in [&mut game, &mut indexed] {
        if world.state.announcing.is_some() {
            pay(world);
        }
        assert_eq!(world.object_view(source).zone, Zone::Graveyard);
        settle(world);
    }
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, action.clone());
    if indexed.state.announcing.is_some() {
        pay(&mut indexed);
    }
    settle(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());

    assert_eq!(game.object_view(below).zone, Zone::Library);
    for artifact in [artifact_land, artifact_creature] {
        let object = game.object_view(artifact);
        assert_eq!(object.zone, Zone::Battlefield);
        assert_eq!(object.controller, player);
    }
    for card in basic_lands
        .into_iter()
        .chain([unrelated, opposing_exile, spell, creature])
    {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
}
