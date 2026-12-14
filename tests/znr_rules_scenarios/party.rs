use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FLEXIBLE: &str = "Mutable Explorer";
const CLERIC: &str = "Priest of Ancient Lore";
const ROGUE: &str = "Brinebarrow Intruder";
const WARRIOR: &str = "Beskir Shieldmate";
const WIZARD: &str = "Academy Loremaster";

const POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::PartySize,
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, POWER)],
    }],
    extras: &CardExtras {
        dynamic_stats: Some(POWER),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::PartySize,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const DISCOUNTED_SPELL: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, REDUCTION)],
    }],
    extras: &CardExtras {
        cost_reductions: &[REDUCTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DISCOUNTED_ACTIVATION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: StatValue::PartySize,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const REVEAL_SUBSET: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::RevealTargetHandSubsetDiscard(
            AmountValue::Stat(StatValue::PartySize),
        )],
    ),
    ..CardRules::EMPTY
};
const FULL_PARTY_REWARD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::Expression {
                value: StatValue::PartySize,
                minimum: Some(4),
                maximum: None,
            },
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_hand(game: &Game, card: CardId) -> Action {
    Action::ChooseHandCard {
        object: Some(game.object_ref(card)),
    }
}

#[test]
fn party_counts_the_largest_assignment_independent_of_battlefield_order() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    for (members, expected) in [
        (&[][..], 0),
        (&[FLEXIBLE][..], 1),
        (&[CLERIC, "Dawnbringer Cleric"][..], 1),
        (&[FLEXIBLE, CLERIC, ROGUE, WARRIOR][..], 4),
        (&[WARRIOR, ROGUE, CLERIC, FLEXIBLE][..], 4),
        (
            &[WIZARD, "Aether Channeler", "Vodalian Mindsinger", FLEXIBLE][..],
            2,
        ),
    ] {
        let mut game = scenario(player);
        let observer = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        for name in members {
            put(&mut game, player, name, Zone::Battlefield);
        }
        assert_eq!(stats(&game, observer), (expected, 2), "{members:?}");
        cast(&mut game, observer, None);
        settle(&mut game);
        assert_eq!(stats(&game, observer), (expected, 2), "{members:?}");
    }
}

#[test]
fn party_uses_current_types_and_control_of_creature_permanents() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let core = put(&mut game, player, "Firdoch Core", Zone::Battlefield);
    let borrowed = put(&mut game, player.other(), CLERIC, Zone::Battlefield);
    put(&mut game, player, WARRIOR, Zone::PhasedOut);
    put(&mut game, player, WIZARD, Zone::Graveyard);
    assert!(game.object_view(core).has_subtype("Cleric"));
    assert_eq!(stats(&game, observer).0, 0);

    game.record_control(game.object_ref(borrowed), player, None);
    assert_eq!(game.object_view(borrowed).owner, player.other());
    assert_eq!(stats(&game, observer).0, 1);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: core,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, observer).0, 2);
}

#[test]
fn party_discounts_spell_and_activation_while_preserving_colored_costs() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &DISCOUNTED_SPELL),
        (Card::GrizzlyBears, &DISCOUNTED_ACTIVATION),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let giant = put(&mut game, player, "Hill Giant", Zone::Hand);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, player, FLEXIBLE, Zone::Battlefield);
    put(&mut game, player, CLERIC, Zone::Battlefield);
    let announce = Action::AnnounceCast { card: giant };
    let activate = Action::AnnounceActivate {
        card: bear,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut game, announce.clone());
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut game, activate.clone());

    put(&mut game, player, WARRIOR, Zone::Battlefield);
    reject(&mut game, announce.clone());
    act(&mut game, activate);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);

    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    act(&mut game, announce);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(giant).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn party_amount_keeps_hand_reveal_private_across_owned_action_paths() {
    let duress = Card::from_name("Duress").unwrap();
    let _rules = fixture_rules::activate(&[(duress, &REVEAL_SUBSET)]);
    let controller = Player::P0;
    let victim = controller.other();
    let mut parent = scenario(controller);
    let flexible = put(&mut parent, controller, FLEXIBLE, Zone::Battlefield);
    put(&mut parent, controller, CLERIC, Zone::Battlefield);
    put(&mut parent, controller, ROGUE, Zone::Battlefield);
    let first = put(&mut parent, victim, "Forest", Zone::Hand);
    let second = put(&mut parent, victim, "Island", Zone::Hand);
    let withheld = put(&mut parent, victim, "Mountain", Zone::Hand);
    let response = put(&mut parent, victim, "Unsummon", Zone::Hand);
    let spell = spawn(&mut parent, controller, duress, Zone::Hand);
    cast(&mut parent, spell, Some(Target::Player(victim)));
    act(&mut parent, Action::Pass);
    cast(&mut parent, response, Some(Target::Card(flexible)));
    pass_pair(&mut parent);
    assert_eq!(parent.object_view(flexible).zone, Zone::Hand);
    pass_pair(&mut parent);

    assert_eq!(parent.actor(), Some(victim));
    assert_eq!(parent.observe(victim).hand_choice.unwrap().required, 2);
    assert!(parent.observe(controller).hand_choice.is_none());
    let hide_cards = |game: &Game| {
        assert!(
            game.observe(controller)
                .objects
                .iter()
                .all(|object| ![first, second, withheld].contains(&object.id))
        );
    };
    hide_cards(&parent);

    let checkpoint = parent.snapshot();
    let selection = choose_hand(&parent, first);
    let revision = parent.revision();
    let index = parent
        .legal_actions()
        .iter()
        .position(|action| *action == selection)
        .unwrap();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    drop(parent);
    act(&mut raw, selection.clone());
    indexed.apply_index(victim, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(
        indexed.apply_index(victim, revision, index),
        Err(Error::StaleRevision)
    );
    assert_eq!(raw.snapshot(), indexed.snapshot());
    for branch in [&mut raw, &mut indexed] {
        hide_cards(branch);
        assert!(branch.observe(controller).hand_choice.is_none());
        reject(branch, selection.clone());
        let choose_second = choose_hand(branch, second);
        act(branch, choose_second.clone());
        assert_eq!(branch.actor(), Some(controller));
        let view = branch.observe(controller).hand_choice.unwrap();
        assert_eq!(view.candidates.len(), 2);
        assert!(view.candidates.contains(&branch.object_ref(first)));
        assert!(view.candidates.contains(&branch.object_ref(second)));
        let choose_withheld = choose_hand(branch, withheld);
        reject(branch, choose_withheld);
        act(branch, choose_second);
        assert_eq!(branch.object_view(second).zone, Zone::Graveyard);
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());

    indexed.restore(&checkpoint).unwrap();
    hide_cards(&indexed);
    act(&mut indexed, selection);
    let reveal = choose_hand(&indexed, withheld);
    act(&mut indexed, reveal.clone());
    act(&mut indexed, reveal);
    assert_eq!(indexed.object_view(withheld).zone, Zone::Graveyard);
    assert_eq!(indexed.object_view(second).zone, Zone::Hand);
    assert_eq!(raw.object_view(withheld).zone, Zone::Hand);
}

#[test]
fn a_full_party_guard_is_checked_at_entry_and_again_on_resolution() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FULL_PARTY_REWARD)]);
    let player = Player::P1;
    let mut root = scenario(player);
    let flexible = put(&mut root, player, FLEXIBLE, Zone::Battlefield);
    put(&mut root, player, CLERIC, Zone::Battlefield);
    put(&mut root, player, ROGUE, Zone::Battlefield);
    let spell = put(&mut root, player, "Grizzly Bears", Zone::Hand);
    let response = put(&mut root, player.other(), "Unsummon", Zone::Hand);

    let mut short = root.clone();
    cast(&mut short, spell, None);
    settle(&mut short);
    assert_eq!(short.state.players[player.index()].life, 20);

    put(&mut root, player, WARRIOR, Zone::Battlefield);
    cast(&mut root, spell, None);
    pass_pair(&mut root);
    assert_eq!(root.state.stack.len(), 1);
    let mut uninterrupted = root.clone();
    settle(&mut uninterrupted);
    assert_eq!(uninterrupted.state.players[player.index()].life, 24);

    act(&mut root, Action::Pass);
    cast(&mut root, response, Some(Target::Card(flexible)));
    settle(&mut root);
    assert_eq!(root.object_view(flexible).zone, Zone::Hand);
    assert_eq!(root.state.players[player.index()].life, 20);
}
