//! Mana-value protection and controlled damage use the source's effective value.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFromChosenManaValueParity],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::ManaValueParity),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleControlledOddManaValueDamage;
const DOUBLER: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE],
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
const PINGER: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility {
        targets: one(TargetRule::Creature),
        program: &[Instruction::Damage(1)],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn enter(g: &mut Game, p: Player, parity: ManaValueParity) -> CardId {
    let id = put(g, p, "Grizzly Bears", Zone::Hand);
    cast(g, id, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
    act(
        g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::ManaValueParity(parity),
        },
    );
    settle(g);
    id
}
fn damage(g: &mut Game, source: CardId, target: Target, preventable: bool) {
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(source),
        target,
        amount: 1,
        combat: false,
        preventable,
    }]);
    assert!(!g.advance_replacements(false));
    g.state_based_actions();
}
fn activate(g: &mut Game, id: CardId, target: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn choose_x(g: &mut Game, id: CardId, x: u32, target: CardId) {
    act(g, Action::AnnounceCast { card: id });
    act(g, Action::ChooseX { value: x });
    act(
        g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(g);
    settle(g);
}

#[test]
fn protection_applies_to_own_spells_blockers_zero_value_tokens_and_preventable_damage() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED)]);
    let p = Player::P0;
    for parity in [ManaValueParity::Odd, ManaValueParity::Even] {
        let mut g = scenario(p);
        let id = enter(&mut g, p, parity);
        let odd = parity == ManaValueParity::Odd;
        let target = Target::Card(id);
        assert_eq!(g.keywords(id).contains(Keywords::PROTECTION_ODD), odd);
        assert_eq!(g.keywords(id).contains(Keywords::PROTECTION_EVEN), !odd);
        let shock = put(&mut g, p, "Shock", Zone::Hand);
        assert_eq!(
            g.cast_target_matches(TargetRule::Any, p, g.object_ref(shock), Card::Shock, target),
            !odd
        );
        let even = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let angel = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
        let token =
            g.create_token_batch_capture(p.other(), Card::DrakeToken, 1, false, None, true)[0].card;
        for (source, blocked) in [(angel, odd), (even, !odd), (token, !odd)] {
            assert_eq!(g.can_block_pair(source, id), !blocked);
            assert_eq!(
                g.activation_target_matches(
                    TargetRule::Creature,
                    p.other(),
                    g.object_ref(source),
                    target
                ),
                !blocked
            );
            let mut branch = g.clone();
            damage(&mut branch, source, target, true);
            assert_eq!(branch.object_view(id).damage, i128::from(!blocked));
            damage(&mut branch, source, target, false);
            assert_eq!(branch.object_view(id).damage, 1 + i128::from(!blocked));
        }
        let copy = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        g.apply_temporary_copy(
            g.object_ref(copy),
            CopyRecipe::new(Card::GrizzlyBears),
            CopyDeadline::EndOfTurn,
        );
        assert!(!g.keywords(copy).intersects(Keywords::PROTECTION_ABILITIES));
    }
}

#[test]
fn entry_choice_is_active_in_projection_and_attachment_legality_tracks_suppression() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let equipment = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let before = g.snapshot();
    let mut seen = Vec::new();
    for parity in [ManaValueParity::Odd, ManaValueParity::Even] {
        FundingState::from_game(&g, &goal).after_entries(
            vec![g.entry_move(id, Zone::Battlefield, false)],
            &[Action::ChooseEntryValue {
                value: EntryChoiceValue::ManaValueParity(parity),
            }],
            &mut |world| {
                let reference = world.reference(id);
                let value = world.entry_value(reference).unwrap();
                let keys = characteristic_query::CharacteristicQuery::in_world(world).keywords(id);
                seen.push((value, keys));
                false
            },
        );
    }
    assert_eq!(seen.len(), 2);
    assert!(seen.iter().all(|(value, keys)| match value {
        EntryChoiceValue::ManaValueParity(ManaValueParity::Odd) =>
            keys.contains(Keywords::PROTECTION_ODD),
        EntryChoiceValue::ManaValueParity(ManaValueParity::Even) =>
            keys.contains(Keywords::PROTECTION_EVEN),
        _ => false,
    }));
    assert_eq!(g.snapshot(), before);
    cast(&mut g, id, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::ManaValueParity(ManaValueParity::Even),
        },
    );
    settle(&mut g);
    let target = g.object_ref(id);
    assert!(!g.equipment_can_attach(g.object_ref(equipment), target));
    assert!(!g.aura_can_enchant(Card::from_name("Pacifism").unwrap(), p, target));
    let blank = put(&mut g, p, "Witness Protection", Zone::Hand);
    cast(&mut g, blank, Some(Target::Card(id)));
    settle(&mut g);
    assert!(!g.keywords(id).contains(Keywords::PROTECTION_EVEN));
    assert!(g.attach_equipment(g.object_ref(equipment), target));
    let pacifism = put(&mut g, p, "Pacifism", Zone::Hand);
    cast(&mut g, pacifism, Some(Target::Card(id)));
    settle(&mut g);
    assert_eq!(g.object_view(pacifism).attached_to, Some(target));
    g.move_object(blank, Zone::Graveyard);
    g.state_based_actions();
    assert!(g.keywords(id).contains(Keywords::PROTECTION_EVEN));
    assert_eq!(g.object_view(equipment).attached_to, None);
    assert_eq!(g.object_view(pacifism).zone, Zone::Graveyard);
}

#[test]
fn alternating_x_domain_excludes_unfundable_and_protected_targets_without_scanning_x() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED), (Card::Shock, &VARIABLE)]);
    let p = Player::P0;
    for (parity, start) in [(ManaValueParity::Odd, 1), (ManaValueParity::Even, 0)] {
        let mut g = scenario(p);
        let target = enter(&mut g, p, parity);
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        let announce = Action::AnnounceCast { card: spell };
        g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
        if start == 1 {
            reject(&mut g, announce.clone());
        }
        g.state.players[0].mana = [0, 0, 0, 1, 0, 10_000];
        act(&mut g, announce);
        let domain = g.x_choice().unwrap();
        assert!(domain.intervals.is_empty());
        assert_eq!(
            domain.alternating,
            [XInterval {
                minimum: start,
                maximum: 10_000 - start
            }]
        );
        assert!(g.observe(p.other()).x_choice.is_none());
        for value in [0, 1, 2, 3, 4, 5, 9_999, 10_000, 10_001] {
            assert_eq!(
                domain.contains(value),
                value % 2 == start && value <= 10_000
            );
        }
        let choices = g.legal_actions();
        for action in &choices {
            if let Action::ChooseX { value } = action {
                assert!(domain.contains(*value));
            }
        }
        reject(&mut g, Action::ChooseX { value: 1 - start });
        let snapshot = g.snapshot();
        let mut branch = g.clone();
        let index = choices
            .iter()
            .position(|a| *a == Action::ChooseX { value: start })
            .unwrap();
        branch.apply_index(p, g.revision(), index).unwrap();
        act(&mut g, Action::ChooseX { value: start });
        assert_eq!(branch.snapshot(), g.snapshot());
        branch.restore(&snapshot).unwrap();
        act(&mut branch, Action::ChooseX { value: start + 30 });
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(target).damage, 1);
    }
}

#[test]
fn activated_target_and_damage_use_the_sources_final_mana_value_before_departure() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &PROTECTED),
        (Card::HillGiant, &PINGER),
        (Card::from_name("Bear Cub").unwrap(), &DOUBLER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let protected = enter(&mut g, p, ManaValueParity::Odd);
    let ordinary = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    let dealer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let recipe = CopyRecipe::new(Card::from_name("Serra Angel").unwrap());
    for (target, expected) in [(protected, 0), (ordinary, 2)] {
        let mut changed = g.clone();
        activate(&mut changed, dealer, target);
        let mut original = changed.clone();
        original.move_object(dealer, Zone::Graveyard);
        settle(&mut original);
        assert_eq!(original.object_view(target).damage, 1);
        changed.apply_temporary_copy(changed.object_ref(dealer), recipe, CopyDeadline::EndOfTurn);
        changed.move_object(dealer, Zone::Graveyard);
        changed.move_object(dealer, Zone::Battlefield);
        settle(&mut changed);
        assert_eq!(changed.object_view(target).damage, expected);
    }
}

#[test]
fn odd_source_multipliers_include_spell_x_permanents_and_only_the_controllers_dealers() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DOUBLER), (Card::Shock, &VARIABLE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let target = put(&mut g, p, "Gigantosaurus", Zone::Battlefield);
    for (x, expected) in [(0, 2), (1, 1), (2, 2)] {
        let mut branch = g.clone();
        let spell = put(&mut branch, p, "Shock", Zone::Hand);
        choose_x(&mut branch, spell, x, target);
        assert_eq!(branch.object_view(target).damage, expected);
    }
    let even = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let odd = put(&mut g, p, "Serra Angel", Zone::Battlefield);
    for (id, expected) in [(even, 19), (foreign, 18), (odd, 16)] {
        damage(&mut g, id, Target::Player(p.other()), true);
        assert_eq!(g.state.players[0].life, expected);
    }
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(odd),
        target: Target::Card(target),
        amount: 1,
        combat: true,
        preventable: true,
    }]);
    if g.advance_replacements(false) {
        choose(&mut g, |a| matches!(a, Action::ChooseReplacement { .. }));
    }
    assert_eq!(g.object_view(target).damage, 4);
}

#[test]
fn a_free_x_spell_does_not_offer_a_target_protected_at_zero() {
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PROTECTED), (Card::Shock, &VARIABLE)]);
    let p = Player::P1;
    for parity in [ManaValueParity::Odd, ManaValueParity::Even] {
        let mut g = scenario(p);
        enter(&mut g, p, parity);
        let spell = put(&mut g, p, "Shock", Zone::Exile);
        assert_eq!(
            g.permitted_cast_available(p, spell, CastMethod::Free, CastFace::Normal, true, false),
            parity == ManaValueParity::Even
        );
        put(&mut g, p, "Bear Cub", Zone::Battlefield);
        assert!(g.permitted_cast_available(
            p,
            spell,
            CastMethod::Free,
            CastFace::Normal,
            true,
            false
        ));
    }
}
