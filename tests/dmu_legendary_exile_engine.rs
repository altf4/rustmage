use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Legendary,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileUntilLesserLegendaryCastFree],
    }],
    ..CardRules::EMPTY
};

#[test]
fn legendary_cast_ignores_land_nonlegendary_and_equal_value_and_keeps_declined_hit() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let spell = put(&mut game, player, "Ghalta, Primal Hunger", Zone::Hand);
    let hit = put(&mut game, player, "Ruby, Daring Tracker", Zone::Library);
    let equal = put(&mut game, player, "Ghalta, Primal Hunger", Zone::Library);
    let land = put(&mut game, player, "Three Tree City", Zone::Library);
    let nonlegendary = put(&mut game, player, "Llanowar Elves", Zone::Library);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for id in [hit, equal, land, nonlegendary] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }

    let saved = game.snapshot();
    let decline = Action::FinishResolutionCasts;
    let mut declined = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == decline)
        .unwrap();
    declined
        .apply_index(player, game.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), saved);
    assert_eq!(declined.object_view(hit).zone, Zone::Exile);
    let bottom = &declined.state.players[player.index()].library[..3];
    assert!(
        [equal, land, nonlegendary]
            .iter()
            .all(|id| bottom.contains(id))
    );

    let hit_action = Action::CastExiledDuringResolution {
        object: game.object_ref(hit),
        face: CastFace::Normal,
    };
    act(&mut game, hit_action);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, decline);
    }
    assert_eq!(game.object_view(hit).zone, Zone::Stack);
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0; 6]
    );
    settle(&mut game);
    assert_eq!(game.object_view(hit).zone, Zone::Battlefield);
}

#[test]
fn legendary_exile_without_a_hit_returns_every_card_and_terminates() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let spell = put(&mut game, player, "Ghalta, Primal Hunger", Zone::Hand);
    let equal = put(&mut game, player, "Ghalta, Primal Hunger", Zone::Library);
    let mut before = game.state.players[player.index()].library.clone();
    cast(&mut game, spell, None);
    settle(&mut game);
    let mut after = game.state.players[player.index()].library.clone();
    before.sort_unstable();
    after.sort_unstable();
    assert_eq!(after, before);
    assert_eq!(game.object_view(equal).zone, Zone::Library);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
}
