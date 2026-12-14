//! Protection evaluates actual source characteristics and ordered ability grants.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::{cards::*, engine::*};

const PLANESWALKER_PROTECTION: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::PROTECTION_PLANESWALKERS,
    ..CardRules::EMPTY
};
const TARGETED_DAMAGE: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: one(TargetRule::Creature),
    program: &[Instruction::Damage(1)],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[TARGETED_DAMAGE],
    ..CardRules::EMPTY
};
const CAT_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::OtherControlledSubtypeProtection {
            subtype: "Cat",
            from: "Dog",
        }],
    }],
    ..CardRules::EMPTY
};
const DOG: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[TARGETED_DAMAGE],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn targeted_damage(game: &mut Game, source: CardId, banned: CardId, legal: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        game,
        Action::ChooseTarget {
            target: Target::Card(banned),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(legal),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
    settle(game);
}

fn strike(game: &mut Game, source: DamageSource, target: CardId, preventable: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Card(target),
        amount: 1,
        combat: false,
        preventable,
    }]);
    game.advance_replacements(true);
}

#[test]
fn planeswalker_protection_uses_actual_kind_for_targeting_and_departed_damage_sources() {
    let _rules = fixture_rules::activate(&[
        (named("Hill Giant"), &PLANESWALKER_PROTECTION),
        (named("Elspeth, Storm Slayer"), &WALKER),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let walker = put(
            &mut game,
            player,
            "Elspeth, Storm Slayer",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 5);
        let protected = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let ordinary = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        targeted_damage(&mut game, walker, protected, ordinary);
        assert_eq!(game.object_view(protected).damage, 0);
        assert_eq!(game.object_view(ordinary).damage, 1);

        let departed_walker = game.damage_source(walker);
        game.move_object(walker, Zone::Graveyard);
        strike(&mut game, departed_walker, protected, true);
        assert_eq!(game.object_view(protected).damage, 0);
        strike(&mut game, departed_walker, protected, false);
        assert_eq!(game.object_view(protected).damage, 1);

        let nonwalker = game.damage_source(ordinary);
        strike(&mut game, nonwalker, protected, true);
        assert_eq!(game.object_view(protected).damage, 2);
    }
}

#[test]
fn subtype_protection_grant_uses_control_source_exclusion_and_layer_six_timestamps() {
    let _rules = fixture_rules::activate(&[
        (named("Prideful Parent"), &CAT_PROVIDER),
        (named("Mischievous Pup"), &DOG),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut root = scenario(opponent);
        let cat = put(&mut root, player, "Helpful Hunter", Zone::Battlefield);
        let provider = put(&mut root, player, "Prideful Parent", Zone::Battlefield);
        let foreign_cat = put(&mut root, opponent, "Helpful Hunter", Zone::Battlefield);
        let dog = put(&mut root, opponent, "Mischievous Pup", Zone::Battlefield);
        let source = root.damage_source(dog);
        assert!(root.protected_from_subtype(cat, |ty| ty == "Dog"));
        for unprotected in [provider, foreign_cat] {
            assert!(!root.protected_from_subtype(unprotected, |ty| ty == "Dog"));
        }

        let mut unstripped = root.clone();
        targeted_damage(&mut unstripped, dog, cat, provider);
        assert_eq!(unstripped.object_view(provider).damage, 1);
        strike(&mut unstripped, source, cat, true);
        assert_eq!(unstripped.object_view(cat).zone, Zone::Battlefield);
        assert_eq!(unstripped.object_view(cat).damage, 0);

        let cat_ref = root.object_ref(cat);
        let dog_ref = root.object_ref(dog);
        let mut removed = root.clone();
        removed.remove_abilities_exact(&[cat_ref], dog_ref, opponent, AnimationDuration::Permanent);
        assert!(!removed.protected_from_subtype(cat, |ty| ty == "Dog"));
        put(&mut removed, player, "Prideful Parent", Zone::Battlefield);
        assert!(removed.protected_from_subtype(cat, |ty| ty == "Dog"));
        strike(&mut removed, source, cat, true);
        assert_eq!(removed.object_view(cat).zone, Zone::Battlefield);
        assert_eq!(removed.object_view(cat).damage, 0);

        let mut moved = root.clone();
        moved.change_controller(cat_ref, opponent);
        assert!(!moved.protected_from_subtype(cat, |ty| ty == "Dog"));
        let source_ref = moved.object_ref(provider);
        moved.change_controller(source_ref, opponent);
        assert!(moved.protected_from_subtype(cat, |ty| ty == "Dog"));
        moved.phase_out_batch(&[provider]);
        assert!(!moved.protected_from_subtype(cat, |ty| ty == "Dog"));

        root.state.active = player;
        root.state.priority = player;
        root.begin_step(Step::BeginCombat);
        act(&mut root, Action::Pass);
        act(&mut root, Action::Pass);
        act(&mut root, Action::Attack { card: cat });
        act(&mut root, Action::FinishAttackers);
        act(&mut root, Action::Pass);
        act(&mut root, Action::Pass);
        reject(
            &mut root,
            Action::Block {
                blocker: dog,
                attacker: cat,
            },
        );
        act(
            &mut root,
            Action::Block {
                blocker: foreign_cat,
                attacker: cat,
            },
        );
    }
}
