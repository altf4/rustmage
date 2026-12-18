//! Chosen-value protection samples an entry event and uses the live or last source mana value.
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionExceptChosenManaValue],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::RandomNumberRange {
            minimum: 2,
            maximum: 4,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const VARIABLE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Damage(1)]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn enter(g: &mut Game, p: Player) -> (CardId, u64) {
    let id = put(g, p, "Grizzly Bears", Zone::Hand);
    cast(g, id, None);
    act(g, Action::Pass);
    let mut future = g.state.rng;
    let number = future.below(3) + 2;
    branch(g, Action::Pass);
    assert!(matches!(g.state.pending, Pending::Priority));
    assert_eq!(g.state.rng, future);
    for player in [p, p.other()] {
        let view = g.observe(player);
        let object = view.objects.iter().find(|o| o.id == id).unwrap();
        assert_eq!(
            object.entry_choice,
            Some(EntryChoiceValue::Number(number as u16))
        );
    }
    (id, number)
}

#[test]
fn entry_number_is_automatic_public_and_projected_without_spending_randomness() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let preview = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let snapshot = g.snapshot();
    let mut values = Vec::new();
    FundingState::from_game(&g, &goal).visit_entry_moves(
        vec![g.entry_move(preview, Zone::Battlefield, false)],
        true,
        None,
        &mut |world| {
            values.push(world.protection_exception(preview));
            false
        },
    );
    assert_eq!(g.snapshot(), snapshot);
    let (id, number) = enter(&mut g, p);
    assert_eq!(values, [Some(number)]);
    let old = g.object_ref(id);
    g.move_object(id, Zone::Hand);
    assert_ne!(g.object_ref(id), old);
    assert_eq!(g.entry_value(old), None);
    let mut future = g.state.rng;
    cast(&mut g, id, None);
    settle(&mut g);
    assert_eq!(g.protection_exception(id), Some(future.below(3) + 2));
    let copy = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.apply_temporary_copy(
        g.object_ref(copy),
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    assert_eq!(g.protection_exception(copy), None);
}

#[test]
fn every_other_value_prevents_damage_targeting_attachment_and_blocks() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let (id, _) = enter(&mut g, p);
    let target = g.object_ref(id);
    let boots = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let two = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let three = put(&mut g, p.other(), "Llanowar Visionary", Zone::Battlefield);
    let four = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let token =
        g.create_token_batch_capture(p.other(), Card::DrakeToken, 1, false, None, true)[0].card;
    for number in 2..=4 {
        g.set_entry_value(target, EntryChoiceValue::Number(number));
        assert_eq!(
            g.equipment_can_attach(g.object_ref(boots), target),
            number == 2
        );
        assert_eq!(
            g.aura_can_enchant(Card::from_name("Pacifism").unwrap(), p, target),
            number == 2
        );
        for (source, value) in [(token, 0), (two, 2), (three, 3), (four, 4)] {
            assert_eq!(g.can_block_pair(source, id), value == number);
            assert_eq!(
                g.activation_target_matches(
                    TargetRule::Creature,
                    p.other(),
                    g.object_ref(source),
                    Target::Card(id)
                ),
                value == number
            );
            for preventable in [true, false] {
                let mut child = g.clone();
                let event = DamageEvent {
                    source: child.damage_source(source),
                    target: Target::Card(id),
                    amount: 1,
                    combat: false,
                    preventable,
                };
                child.move_object(source, Zone::Graveyard);
                child.apply_damage_batch(&[event]);
                assert!(!child.advance_replacements(false));
                assert_eq!(
                    child.object_view(id).damage,
                    i128::from(!preventable || number == value)
                );
            }
        }
    }
    g.set_entry_value(target, EntryChoiceValue::Number(4));
    let blank = put(&mut g, p, "Stop Cold", Zone::Hand);
    cast(&mut g, blank, Some(Target::Card(id)));
    settle(&mut g);
    assert_eq!(g.protection_exception(id), None);
    assert!(g.equipment_can_attach(g.object_ref(boots), target));
    g.move_object(blank, Zone::Graveyard);
    assert_eq!(g.protection_exception(id), Some(4));
}

#[test]
fn a_single_interior_x_is_fundable_and_legal_with_an_exact_protection_exception() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED), (Card::Shock, &VARIABLE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let (id, number) = enter(&mut g, p);
    let x = number as u32 - 1;
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let announce = Action::AnnounceCast { card: spell };
    g.state.players[0].mana = [0, 0, 0, 1, 0, x - 1];
    reject(&mut g, announce.clone());
    g.state.players[0].mana = [0, 0, 0, 1, 0, 10000];
    branch(&mut g, announce);
    assert_eq!(
        g.x_choice().unwrap().intervals,
        [XInterval {
            minimum: x,
            maximum: x
        }]
    );
    reject(&mut g, Action::ChooseX { value: x + 1 });
    branch(&mut g, Action::ChooseX { value: x });
    aim(&mut g, Target::Card(id));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(id).damage, 1);
}

#[test]
fn a_simultaneous_entry_projects_distinct_rolls_in_active_player_order() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.rng.0 = 0;
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Hand);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let moves = [foreign, own]
        .map(|card| g.entry_move(card, Zone::Battlefield, false))
        .to_vec();
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let before = g.snapshot();
    let mut projected = Vec::new();
    FundingState::from_game(&g, &goal).visit_entry_moves(moves.clone(), true, None, &mut |world| {
        projected.push([own, foreign].map(|id| world.protection_exception(id)));
        false
    });
    assert_eq!(g.snapshot(), before);
    let mut future = g.state.rng;
    let expected = [Some(future.below(3) + 2), Some(future.below(3) + 2)];
    assert_ne!(expected[0], expected[1]);
    g.stage_entries(moves, None);
    assert!(!g.advance_entries());
    assert_eq!(g.state.rng, future);
    assert_eq!(
        [own, foreign].map(|id| g.protection_exception(id)),
        expected
    );
    assert_eq!(projected, [expected]);
}

#[test]
fn mode_selection_requires_a_fundable_x_with_a_legal_target() {
    const MODAL: CardRules = CardRules {
        effect: Effect::Modal(&[
            SpellMode {
                text: "Gain 1 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
            },
            SpellMode {
                text: "Deal 1 damage to target creature.",
                targets: one(TargetRule::Creature),
                program: &[Instruction::Damage(1)],
            },
        ]),
        ..VARIABLE
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED), (Card::Shock, &MODAL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let (id, _) = enter(&mut g, p);
    g.set_entry_value(g.object_ref(id), EntryChoiceValue::Number(4));
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    for generic in [0, 2, 3] {
        let mut child = g.clone();
        child.state.players[0].mana = [0, 0, 0, 1, 0, generic];
        branch(&mut child, Action::AnnounceCast { card: spell });
        let damage = Action::ChooseMode { mode: 1 };
        if generic < 3 {
            reject(&mut child, damage);
            branch(&mut child, Action::ChooseMode { mode: 0 });
            branch(&mut child, Action::ChooseX { value: 0 });
        } else {
            branch(&mut child, damage);
            assert_eq!(
                child.x_choice().unwrap().intervals,
                [XInterval {
                    minimum: 3,
                    maximum: 3
                }]
            );
            branch(&mut child, Action::ChooseX { value: 3 });
            aim(&mut child, Target::Card(id));
        }
        pay(&mut child);
        settle(&mut child);
        assert_eq!(child.object_view(id).damage, i128::from(generic == 3));
    }
}

#[test]
fn a_departing_ability_source_preserves_changed_mana_value_for_targeting_and_damage() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let (id, _) = enter(&mut g, p);
    let target = g.object_ref(id);
    g.set_entry_value(target, EntryChoiceValue::Number(4));
    let archer = put(&mut g, p, "Skeleton Archer", Zone::Hand);
    cast(&mut g, archer, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    aim(&mut g, Target::Card(id));
    let old = g.object_ref(archer);
    for (changed, phased) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut pending = g.clone();
        if changed {
            // Both values are even. Neither event-time parity nor the Archer's
            // original characteristics suffice for the resolution checks.
            let mut recipe = CopyRecipe::new(Card::from_name("Bear Cub").unwrap());
            if phased {
                // With the same name, the mana value alone requires a snapshot.
                recipe.overrides = Some(CopyOverrides {
                    name: Some("Skeleton Archer"),
                    ..CopyOverrides::NONE
                });
            }
            pending.apply_temporary_copy(old, recipe, CopyDeadline::EndOfTurn);
            assert_eq!(
                pending.object_view(archer).name,
                if phased {
                    "Skeleton Archer"
                } else {
                    "Bear Cub"
                }
            );
        }
        if phased {
            pending.phase_out_batch(&[archer]);
            assert_eq!(old, pending.object_ref(archer));
        } else {
            pending.move_object(archer, Zone::Hand);
            assert_ne!(old, pending.object_ref(archer));
        }
        let item = pending.state.stack.last().unwrap();
        // A zone change refreshes the packet's damage facts. Phasing
        // preserves the event facts and consults the separate departure data.
        assert_eq!(
            item.source.unwrap().facts.source_mana_value,
            if changed && !phased { 2 } else { 4 }
        );
        assert_eq!(item.targeting_lki.is_some(), changed);
        for value in [2, 4] {
            let mut child = pending.clone();
            child.set_entry_value(target, EntryChoiceValue::Number(value));
            branch(&mut child, Action::Pass);
            branch(&mut child, Action::Pass);
            assert_eq!(
                child.object_view(id).damage,
                i128::from((value == 2) == changed)
            );
        }
    }
}
