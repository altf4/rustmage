use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            generic: 7,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SacrificeAttachmentGrantor,
            Instruction::Draw(PlayerSet::EventObjectController, 1),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn creature_controller_pays_but_the_current_or_last_aura_controller_draws() {
    let definition = Card::from_name("Ossification").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &AURA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let aura = put(&mut game, player, "Ossification", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    let grantor = game.object_ref(aura);
    let activate = Action::AnnounceAttachedAbility {
        grantor,
        ability: 0,
    };
    reject(&mut game, activate.clone());
    game.state.active = player.other();
    game.state.priority = player.other();
    act(&mut game, activate);
    pay(&mut game);

    let mut departed = game.clone();
    departed.change_controller(grantor, player.other());
    departed.move_object(aura, Zone::Exile);
    settle(&mut departed);
    assert_eq!(
        departed.state.players[player.other().index()].cards_drawn_this_turn,
        1
    );
    assert_eq!(
        departed.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    assert_eq!(departed.object_view(aura).zone, Zone::Exile);

    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(
        game.state.players[player.other().index()].cards_drawn_this_turn,
        0
    );
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
}
