use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Any),
        program: &[Instruction::DamageByObject {
            actor: DamageActor::Event(AmountValue::Fixed(3)),
            players: None,
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        attachment_activation_sacrifice_costs: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn ability_targets_as_the_bearer_and_the_sacrificed_equipment_deals_damage() {
    let player = Player::P0;
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &EQUIPMENT)]);
    let mut base = scenario(player);
    let equipment = spawn(&mut base, player, bow, Zone::Battlefield);
    let bearer = put(&mut base, player, "Hill Giant", Zone::Battlefield);
    let protected = put(&mut base, player.other(), "Bear Cub", Zone::Battlefield);
    base.state.objects[protected as usize].gained_keywords = Keywords::PROTECTION_COLORLESS;
    base.state.objects[bearer as usize].gained_keywords = Keywords::LIFELINK;
    let grantor = base.object_ref(equipment);
    assert!(base.attach_equipment(grantor, base.object_ref(bearer)));
    let activate = Action::AnnounceAttachedAbility {
        grantor,
        ability: 0,
    };
    let mut stolen = base.clone();
    stolen.change_controller(grantor, player.other());
    reject(&mut stolen, activate.clone());

    for (target, lifelink) in [
        (Target::Player(player.other()), false),
        (Target::Player(player.other()), true),
        (Target::Card(protected), false),
    ] {
        let mut game = base.clone();
        if lifelink {
            game.state.objects[equipment as usize].gained_keywords = Keywords::LIFELINK;
        }
        act(&mut game, activate.clone());
        act(&mut game, Action::ChooseTarget { target });
        pay(&mut game);
        assert!(game.object_view(bearer).tapped);
        assert_eq!(game.object_view(equipment).zone, Zone::Graveyard);
        game.move_object(equipment, Zone::Hand);
        game.move_object(bearer, Zone::Graveyard);
        let life = game.state.players[player.index()].life;
        let opponent_life = game.state.players[player.other().index()].life;
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            life + if lifelink { 3 } else { 0 }
        );
        if target == Target::Card(protected) {
            assert_eq!(game.object_view(protected).zone, Zone::Battlefield);
            assert_eq!(game.object_view(protected).damage, 0);
        } else {
            assert_eq!(
                game.state.players[player.other().index()].life,
                opponent_life - 3
            );
        }
    }
}

#[test]
fn the_recipient_subtype_gates_only_the_conditional_activation() {
    const CONDITIONAL: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalActivation {
                ability: 0,
                condition: StatValue::AttachedPermanentHasSubtype("Bear"),
            }],
        }],
        ..EQUIPMENT
    };
    let bow = Card::from_name("Short Bow").unwrap();
    let _scope = fixture_rules::activate(&[(bow, &CONDITIONAL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let equipment = spawn(&mut g, p, bow, Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let grantor = g.object_ref(equipment);
    let start = Action::AnnounceAttachedAbility {
        grantor,
        ability: 0,
    };
    assert!(g.attach_equipment(grantor, g.object_ref(giant)));
    reject(&mut g, start.clone());
    assert!(g.attach_equipment(grantor, g.object_ref(bear)));
    act(&mut g, start);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pay(&mut g);
    assert!(g.object_view(bear).tapped);
    assert!(!g.object_view(giant).tapped);
}
