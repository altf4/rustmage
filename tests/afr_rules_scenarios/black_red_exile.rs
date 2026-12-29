//! Public exile incarnations, chosen hand cards, and bounded play permissions.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};
const OPPONENT: TargetPlan = one(TargetRule::OPPONENT);
const SKULL: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Source,
                result: ArrivalExile::RememberOrSkip(2),
            },
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Append,
            },
            Instruction::GrantLimitedExilePlays {
                limit: 1,
                next_turn: true,
                life_instead_of_mana: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const PRISONERS: CardRules = CardRules {
    effect: Effect::Spell(
        OPPONENT,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Targeted,
                amount: AmountValue::Fixed(3),
                result: LibraryExile::Remember,
            },
            Instruction::ChooseExileForAnyColorPlayThroughNextTurn {
                owner: PlayerSet::Targeted,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const TRAPS: CardRules = CardRules {
    effect: Effect::Spell(
        OPPONENT,
        &[
            Instruction::RevealTargetHandExileNonlandRemember,
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Kinds(8),
                    LibrarySelectionFilter::Keyword(Keywords::FLASH),
                ]),
                skip: 2,
            },
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::Skip(1),
            Instruction::lose_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
const CUBE: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ManaValueExactly {
            base: &TargetRule::CreatureExiledUntilSourceLeaves,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        program: &[
            Instruction::ActivationX,
            Instruction::PutExileTargetsIntoGraveyards,
        ],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn check_branch(g: &mut Game, action: Action) {
    let snap = g.snapshot();
    let i = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut branch = g.clone();
    branch
        .apply_index(g.actor().unwrap(), g.revision(), i)
        .unwrap();
    act(g, action.clone());
    assert_eq!(branch.snapshot(), g.snapshot());
    branch.restore(&snap).unwrap();
    act(&mut branch, action);
    assert_eq!(branch.snapshot(), g.snapshot());
}
#[test]
fn death_exiles_the_exact_card_before_granting_one_shared_land_or_spell_play() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SKULL)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let skull = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let land = put(&mut g, p, "Mountain", Zone::Library);
        g.move_object(skull, Zone::Graveyard);
        g.prepare_triggers();
        let mut stale = g.clone();
        stale.move_object(skull, Zone::Hand);
        stale.move_object(skull, Zone::Graveyard);
        passes(&mut stale);
        assert_eq!(stale.object_view(land).zone, Zone::Library);
        assert!(stale.observe(p).paid_exile_allowances.is_empty());
        let mut empty = g.clone();
        let ids = empty.state.players[p.index()].library.clone();
        for id in ids {
            empty.move_object(id, Zone::Graveyard);
        }
        passes(&mut empty);
        assert_eq!(
            empty.observe(p).paid_exile_allowances[0].objects,
            [empty.object_ref(skull)]
        );
        passes(&mut g);
        let view = g.observe(p.other());
        let grant = &view.paid_exile_allowances[0];
        assert_eq!(grant.objects, [g.object_ref(skull), g.object_ref(land)]);
        assert_eq!(grant.remaining, 1);
        assert_eq!(grant.expiry, ExilePlayExpiry::EndOfNextTurn);
        let land_action = Action::PlayExileAllowanceLand {
            object: g.object_ref(land),
            allowance: grant.id,
        };
        let cast = Action::AnnounceExileAllowance {
            object: g.object_ref(skull),
            allowance: grant.id,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        let mut casted = g.clone();
        act(&mut casted, cast.clone());
        pay(&mut casted);
        assert!(casted.observe(p).paid_exile_allowances.is_empty());
        assert_eq!(casted.object_view(skull).zone, Zone::Stack);
        assert!(!casted.legal_actions().contains(&land_action));
        check_branch(&mut g, land_action);
        assert_eq!(g.object_view(land).zone, Zone::Battlefield);
        assert!(g.observe(p).paid_exile_allowances.is_empty());
        reject(&mut g, cast);
    }
}
#[test]
fn opponent_library_choice_authorizes_only_one_public_card_with_ordinary_color_flexibility() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &PRISONERS)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let other = p.other();
        let spell = put(&mut g, p, "Opt", Zone::Hand);
        let land = put(&mut g, other, "Mountain", Zone::Library);
        let bear = put(&mut g, other, "Grizzly Bears", Zone::Library);
        let shock = put(&mut g, other, "Shock", Zone::Library);
        let outsider = put(&mut g, p, "Shock", Zone::Exile);
        cast(&mut g, spell, Some(Target::Player(other)));
        passes(&mut g);
        let candidates = g.observe(p).milled_choice.unwrap().candidates;
        assert_eq!(
            candidates,
            [g.object_ref(shock), g.object_ref(bear), g.object_ref(land)]
        );
        assert!(
            g.observe(other)
                .objects
                .iter()
                .any(|o| o.id == bear && o.zone == Zone::Exile)
        );
        let invalid = g.object_ref(outsider);
        reject(&mut g, Action::SelectMilled { object: invalid });
        reject(&mut g, Action::FinishMilledSelection);
        let chosen = g.object_ref(shock);
        check_branch(&mut g, Action::SelectMilled { object: chosen });
        let perms = g.observe(other).exile_permissions;
        assert_eq!(perms.len(), 1);
        assert_eq!(perms[0].object, chosen);
        assert!(perms[0].spend_any_color && !perms[0].spend_any_mana);
        assert_eq!(perms[0].expiry, ExilePlayExpiry::EndOfNextTurn);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        act(&mut g, Action::AnnounceExile { card: shock });
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(other),
            },
        );
        pay(&mut g);
        passes(&mut g);
        assert_eq!(g.state.players[other.index()].life, 18);
        assert_eq!(g.object_view(land).zone, Zone::Exile);
        assert_eq!(g.object_view(bear).zone, Zone::Exile);
    }
}
#[test]
fn hand_exile_tests_the_actual_card_in_exile_and_pays_the_other_branch_for_an_empty_choice() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TRAPS)]);
    for p in [Player::P0, Player::P1] {
        for (name, enemy_loses) in [
            ("Shock", true),
            ("Brineborn Cutthroat", true),
            ("Grizzly Bears", false),
            ("Forest", false),
        ] {
            let mut g = scenario(p);
            let enemy = p.other();
            let spell = put(&mut g, p, "Opt", Zone::Hand);
            let selected = put(&mut g, enemy, name, Zone::Hand);
            let land = put(&mut g, enemy, "Forest", Zone::Hand);
            cast(&mut g, spell, Some(Target::Player(enemy)));
            passes(&mut g);
            if name != "Forest" {
                let invalid = g.object_ref(land);
                reject(
                    &mut g,
                    Action::ChooseHandCard {
                        object: Some(invalid),
                    },
                );
                reject(&mut g, Action::ChooseHandCard { object: None });
                let reference = g.object_ref(selected);
                check_branch(
                    &mut g,
                    Action::ChooseHandCard {
                        object: Some(reference),
                    },
                );
                assert_eq!(g.object_view(selected).zone, Zone::Exile);
            }
            assert_eq!(
                g.state.players[enemy.index()].life,
                if enemy_loses { 19 } else { 20 }
            );
            assert_eq!(
                g.state.players[p.index()].life,
                if enemy_loses { 20 } else { 19 }
            );
        }
    }
}
#[test]
fn source_linked_target_uses_exact_announced_x_and_ignores_other_cubes_and_returned_cards() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CUBE)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let enemy = p.other();
        let first = put(&mut g, p, "Hill Giant", Zone::Hand);
        let bear = put(&mut g, enemy, "Grizzly Bears", Zone::Battlefield);
        let other_bear = put(&mut g, enemy, "Bear Cub", Zone::Battlefield);
        let other = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        g.exile_objects_until_source_leaves(g.object_ref(other), &[g.object_ref(other_bear)]);
        cast(&mut g, first, None);
        passes(&mut g);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(bear),
            },
        );
        passes(&mut g);
        assert_eq!(g.object_view(bear).zone, Zone::Exile);
        act(
            &mut g,
            Action::AnnounceActivate {
                card: first,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(&mut g, Action::ChooseX { value: 1 });
        check_branch(&mut g, Action::ChooseX { value: 2 });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(other_bear),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(bear),
            },
        );
        pay(&mut g);
        let mut blink = g.clone();
        blink.move_object(first, Zone::Hand);
        passes(&mut blink);
        assert_eq!(blink.object_view(bear).zone, Zone::Battlefield);
        passes(&mut g);
        assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
        g.move_object(first, Zone::Hand);
        assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
        assert_eq!(g.object_view(other_bear).zone, Zone::Exile);
    }
}
