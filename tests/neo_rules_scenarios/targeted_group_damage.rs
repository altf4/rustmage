use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const WAVE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
        ]),
        &[Instruction::DamageTargetAndPermanents {
            target_group: 0,
            player_group: 1,
            target_amount: 2,
            permanent_amount: 1,
            kinds: 1,
            excluded_kinds: 16,
        }],
    ),
    ..CardRules::EMPTY
};
const PROTECT: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::PlayerHexproofThisTurn]),
    ..CardRules::EMPTY
};

#[test]
fn two_targets_and_matching_nonartifact_creatures_take_a_single_damage_batch() {
    let _fixture = fixture_rules::activate(&[
        (Card::Divination, &WAVE),
        (Card::from_name("Opt").unwrap(), &PROTECT),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let opponent = player.other();
        let first = put(&mut g, opponent, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, opponent, "Bear Cub", Zone::Battlefield);
        let own = put(&mut g, player, "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut g, opponent, "Hill Giant", Zone::Battlefield);
        g.add_characteristics_to(
            &[g.object_ref(artifact)],
            CharacteristicAddition {
                card_types: 16,
                creature_types: &[],
                colors: 0,
                duration: AnimationDuration::Permanent,
            },
        );
        let wave = put(&mut g, player, "Divination", Zone::Hand);
        let mut same_player = g.clone();
        announce(
            &mut same_player,
            wave,
            &[Target::Player(opponent), Target::Player(opponent)],
        );
        settle(&mut same_player);
        assert_eq!(
            same_player.observe(opponent).players[opponent.index()].life,
            18
        );
        assert_eq!(same_player.object_view(first).damage, 1);

        announce(
            &mut g,
            wave,
            &[Target::Card(first), Target::Player(opponent)],
        );
        let mut protected = g.clone();
        let shield = put(&mut protected, opponent, "Opt", Zone::Hand);
        act(&mut protected, Action::Pass);
        cast(&mut protected, shield, None);
        settle(&mut protected);
        assert_eq!(protected.object_view(first).damage, 2);
        assert_eq!(protected.object_view(other).damage, 0);

        let mut lost = g.clone();
        lost.move_object(first, Zone::Hand);
        settle(&mut lost);
        assert_eq!(lost.object_view(other).damage, 1);

        g.add_counter(first, CounterKind::Shield, 1);
        settle(&mut g);
        assert_eq!(g.object_view(first).damage, 0);
        assert_eq!(g.counter_count(first, CounterKind::Shield), 0);
        assert_eq!(g.object_view(other).damage, 1);
        assert_eq!(g.object_view(own).damage, 0);
        assert_eq!(g.object_view(artifact).damage, 0);
    }
}
