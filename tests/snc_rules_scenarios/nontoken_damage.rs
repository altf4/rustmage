//! One untargeted damage batch samples physical creature status on both sides.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const NON_TOKEN_SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::Nontoken],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(3),
                players: GroupDamagePlayers::None,
                target_amount: 0,
                exile_if_dies: None,
            },
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_batch_spares_both_players_tokens_and_uses_current_creature_status() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &NON_TOKEN_SWEEP)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let shielded = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.add_counter(shielded, CounterKind::Shield, 1);
        let unanimated = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        let animated = put(&mut game, player, "Restless Cottage", Zone::Battlefield);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: animated,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        settle(&mut game);
        let own_token = spawn(&mut game, player, Card::DrakeToken, Zone::Battlefield);
        let enemy_token = spawn(
            &mut game,
            player.other(),
            Card::DrakeToken,
            Zone::Battlefield,
        );
        let physical = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let drake = game.copiable_recipe(game.object_ref(enemy_token));
        game.apply_temporary_copy(game.object_ref(physical), drake, CopyDeadline::EndOfTurn);
        assert!(!game.object_view(physical).is_token());
        assert!(game.object_view(animated).is_creature());
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None);

        act(&mut game, Action::Pass);
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        indexed
            .apply_index(player.other(), indexed.revision(), index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), indexed.snapshot());
        for killed in [own, physical] {
            assert_eq!(game.object_view(killed).zone, Zone::Graveyard);
        }
        assert_eq!(game.counter_count(shielded, CounterKind::Shield), 0);
        for spared in [shielded, own_token, enemy_token, unanimated] {
            let card = game.object_view(spared);
            assert_eq!(card.zone, Zone::Battlefield);
            assert_eq!(card.damage, 0);
        }
        let land = game.object_view(animated);
        assert_eq!(land.zone, Zone::Battlefield);
        assert_eq!(land.damage, 3);
    }
}
