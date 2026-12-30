use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BOOST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::Legendary],
            effect: BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 0,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::INDESTRUCTIBLE,
            },
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn temporary_legendary_creature_boost_freezes_resolving_cohort_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &BOOST)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(
        &mut game,
        player,
        "Norin, Swift Survivalist",
        Zone::Battlefield,
    );
    let enemy = put(
        &mut game,
        player.other(),
        "Ghalta, Primal Hunger",
        Zone::Battlefield,
    );
    let ordinary = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let late = put(
        &mut game,
        player,
        "Ghalta, Primal Hunger",
        Zone::Battlefield,
    );
    for id in [enemy, ordinary, walker, late] {
        assert!(
            !game
                .object_view(id)
                .keywords
                .contains(Keywords::INDESTRUCTIBLE)
        );
    }
    game.change_controller(game.object_ref(own), player.other());
    assert_eq!(stats(&game, own), (3, 1));
    assert!(
        game.object_view(own)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    game.finish_cleanup();
    assert_eq!(stats(&game, own), (2, 1));
    assert!(
        !game
            .object_view(own)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}
