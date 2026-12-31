//! Multiple power-damage sources read one unchanged battlefield.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const GROUP: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPOSING_CREATURE),
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::HasCounter(CounterKind::PlusOne)],
            effect: BattlefieldGroupEffect::DealPowerDamageToTarget,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn simultaneous_power_damage_shares_one_stat_inventory_between_dealers() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &GROUP)]);
    let p = Player::P0;
    for (dealers, providers) in [(1, 80), (40, 40), (40, 80), (80, 80)] {
        let mut game = scenario(p);
        let victim = put(&mut game, p.other(), "Ancient Brontodon", Zone::Battlefield);
        let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
        let rats: Vec<_> = (0..providers)
            .map(|_| put(&mut game, p, "Rat Colony", Zone::Battlefield))
            .collect();
        let sources = &rats[..dealers];
        for &id in sources {
            game.add_counter(id, CounterKind::PlusOne, 1);
        }
        cast(&mut game, spell, Some(Target::Card(victim)));
        let item = game.state.stack.last().unwrap().clone();
        // Isolate the group instruction and sample before state-based actions.
        Game::take_layered_stat_work();
        game.group_power_damage_to_target(&item, sources);
        let (visits, _) = Game::take_layered_stat_work();
        assert_eq!(
            game.object_view(victim).damage,
            (dealers * (providers + 2)) as i128
        );
        assert!(
            visits <= 8 * (dealers + providers),
            "{visits} stat providers visited for {dealers} dealers among {providers} Rats"
        );
    }
}
