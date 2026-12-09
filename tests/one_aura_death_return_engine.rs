use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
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
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCardToBattlefieldUnderControl],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attached_death_returns_only_the_exact_creature_untapped_to_the_auras_controller() {
    let aura = Card::from_name("Witness Protection").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &AURA)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let spell = spawn(&mut game, player, aura, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(creature)));
        settle(&mut game);
        game.state.objects[creature as usize].tapped = true;
        game.move_object(creature, Zone::Graveyard);
        game.give_priority();
        game.prepare_triggers();
        let arrival = game.object_ref(creature);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.controller, player);
        let mut rekeyed = game.clone();
        rekeyed.move_object(creature, Zone::Exile);
        rekeyed.move_object(creature, Zone::Graveyard);
        assert_ne!(rekeyed.object_ref(creature), arrival);
        settle(&mut rekeyed);
        assert_eq!(rekeyed.object_view(creature).zone, Zone::Graveyard);

        let saved = game.snapshot();
        settle(&mut game);
        let returned = game.object_view(creature);
        assert_eq!(returned.zone, Zone::Battlefield);
        assert_eq!(returned.owner, player.other());
        assert_eq!(returned.controller, player);
        assert!(!returned.tapped);
        game.restore(&saved).unwrap();
        settle(&mut game);
        assert_eq!(game.object_view(creature), returned);
    }
}
