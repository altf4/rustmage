use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ALL: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Player {
    opponent_only: true,
}));
const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TARGET,
        &[Instruction::ChooseHalfRoundedDown {
            players: PlayerSet::Targeted,
            kind: EffectChoiceKind::Discard,
            filter: ALL,
        }],
    ),
    ..CardRules::EMPTY
};
const SACRIFICE: CardRules = CardRules {
    effect: Effect::Spell(
        TARGET,
        &[Instruction::ChooseHalfRoundedDown {
            players: PlayerSet::Targeted,
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                nonland: true,
                ..ALL
            },
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_target_discards_half_their_hand_down_with_a_private_exact_choice() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &DISCARD)]);
    for caster in [Player::P0, Player::P1] {
        let target = caster.other();
        let mut game = scenario(caster);
        let spell = put(&mut game, caster, "Opt", Zone::Hand);
        let own = put(&mut game, caster, "Forest", Zone::Hand);
        let hand: Vec<_> = (0..3)
            .map(|_| put(&mut game, target, "Island", Zone::Hand))
            .collect();
        cast(&mut game, spell, Some(Target::Player(target)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(target));
        reject(&mut game, Action::Discard { card: own });
        assert!(
            !game
                .observe(caster)
                .objects
                .iter()
                .any(|object| hand.contains(&object.id))
        );

        let action = Action::Discard { card: hand[0] };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(target, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(hand[0]).zone, Zone::Graveyard);
        for unchosen in [own, hand[1], hand[2]] {
            assert_eq!(game.object_view(unchosen).zone, Zone::Hand);
        }
    }
}

#[test]
fn a_target_with_three_nonlands_sacrifices_one_even_if_they_control_other_lands() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SACRIFICE)]);
    let caster = Player::P0;
    let target = caster.other();
    let mut game = scenario(caster);
    let spell = put(&mut game, caster, "Opt", Zone::Hand);
    let own = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, target, "Forest", Zone::Battlefield);
    let creature = put(&mut game, target, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, target, "Candy Trail", Zone::Battlefield);
    let enchantment = put(&mut game, target, "Rest in Peace", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Player(target)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(target));
    for excluded in [land, own] {
        let object = game.object_ref(excluded);
        reject(&mut game, Action::Sacrifice { object });
    }
    let object = game.object_ref(enchantment);
    act(&mut game, Action::Sacrifice { object });
    assert_eq!(game.state.pending, Pending::Priority);
    assert_ne!(game.object_view(enchantment).zone, Zone::Battlefield);
    for unchosen in [own, land, creature, artifact] {
        assert_eq!(game.object_view(unchosen).zone, Zone::Battlefield);
    }
}
