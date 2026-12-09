use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureActivation(0)],
    }],
    ..CardRules::EMPTY
};
const SPIRIT: Card = Card::from_catalogue_id(5326);

#[test]
fn tap_ability_is_granted_to_own_tokens_and_nontokens_and_uses_recipient() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let spirit = game.create_token_batch_capture(player, SPIRIT, 1, false, None, true)[0];
    let provider_ref = game.object_ref(provider);
    let activate = |source| Action::AnnounceCreatureGrant {
        source,
        grantor: provider_ref,
        ability: 0,
    };
    let legal = game.legal_actions();
    assert!(legal.contains(&activate(provider_ref)));
    assert!(legal.contains(&activate(game.object_ref(bear))));
    for object in [spirit, game.object_ref(artifact), game.object_ref(enemy)] {
        reject(&mut game, activate(object));
    }
    game.state.objects[spirit.card as usize].summoning_sick = false;
    act(&mut game, activate(spirit));
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    assert!(game.object_view(spirit.card).tapped);
    assert!(!game.object_view(provider).tapped);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().object,
        spirit
    );
    game.move_object(provider, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    let bearer = game.object_ref(bear);
    reject(&mut game, activate(bearer));
}
