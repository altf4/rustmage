//! The exact as-entry choice supplies live inhibition and acquired abilities.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const RED_COUNTER: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        colored: [0, 0, 0, 1, 0, 0],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::PutCounters {
        subject: Subject::Source,
        kind: CounterKind::PlusOne,
        amount: 1,
    }],
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
};
const FENCE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[RED_COUNTER],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::EntryChosenPermanentActivationsProhibited],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::InheritChosenPermanentNonloyaltyActivationsWithAnyColor,
            ],
        },
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::OptionalNonlandPermanent),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DONOR: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[RED_COUNTER],
    ..CardRules::EMPTY
};
const GIVER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[RED_COUNTER],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledNontokenCreatureActivation(
            0,
        )],
    }],
    ..CardRules::EMPTY
};
const MANA_AND_LOYALTY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(WHITE))],
            ..RED_COUNTER
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            sorcery: true,
            ..RED_COUNTER
        },
    ],
    ..CardRules::EMPTY
};

fn enter_fence(game: &mut Game, player: Player) -> CardId {
    let source = put(game, player, "Grizzly Bears", Zone::Hand);
    cast(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    source
}

fn name(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn chosen(object: ObjectRef) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(object),
    }
}

fn ordinary_activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn inherited_activation(row: InheritedAbilityView) -> Action {
    Action::AnnounceInheritedAbility {
        source: row.source,
        slot: row.slot,
        counter_payment: Counters::default(),
    }
}

#[test]
fn choice_is_optional_untargeted_and_exact_with_live_granted_activations() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &FENCE),
        (Card::HillGiant, &DONOR),
        (name("Candy Trail"), &GIVER),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let donor = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let other_donor = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let token = spawn(&mut game, opponent, Card::DrakeToken, Zone::Battlefield);
        put(&mut game, opponent, "Candy Trail", Zone::Battlefield);
        game.state.objects[donor as usize].gained_keywords = Keywords::HEXPROOF;
        let fence = enter_fence(&mut game, player);
        let donor_ref = game.object_ref(donor);
        assert!(matches!(game.state.pending, Pending::EntryValue { .. }));
        let land_ref = game.object_ref(land);
        reject(&mut game, chosen(land_ref));
        let stale = ObjectRef {
            generation: donor_ref.generation + 1,
            ..donor_ref
        };
        reject(&mut game, chosen(stale));
        assert!(
            game.legal_actions()
                .contains(&chosen(game.object_ref(token)))
        );

        let mut declined = game.clone();
        act(
            &mut declined,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::Declined,
            },
        );
        assert!(declined.observe(player).inherited_abilities.is_empty());
        assert!(declined.entry_value(declined.object_ref(fence)).is_none());
        declined.state.priority = opponent;
        assert!(
            declined
                .legal_actions()
                .contains(&ordinary_activation(donor, 0))
        );

        let saved = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == chosen(donor_ref))
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, chosen(donor_ref));
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(
            game.entry_value(game.object_ref(fence)),
            Some(EntryChoiceValue::Object(donor_ref))
        );
        indexed.restore(&saved).unwrap();
        assert!(matches!(indexed.state.pending, Pending::EntryValue { .. }));

        let mut opposition = game.clone();
        opposition.state.priority = opponent;
        reject(&mut opposition, ordinary_activation(donor, 0));
        assert!(
            opposition
                .legal_actions()
                .contains(&ordinary_activation(other_donor, 0))
        );
        opposition.phase_out_batch(&[fence]);
        assert!(
            opposition
                .legal_actions()
                .contains(&ordinary_activation(donor, 0))
        );
        opposition.phase_in_for_untap(player);
        reject(&mut opposition, ordinary_activation(donor, 0));

        let mut changed_controller = game.clone();
        changed_controller.change_controller(donor_ref, player);
        reject(&mut changed_controller, ordinary_activation(donor, 0));
        assert!(
            changed_controller
                .observe(player)
                .inherited_abilities
                .iter()
                .any(|row| row.donor == donor_ref)
        );

        game.state.players[player.index()].mana = BLUE;
        reject(&mut game, ordinary_activation(fence, 0));
        let ability = game
            .observe(player)
            .inherited_abilities
            .into_iter()
            .find(|ability| {
                ability.source.card == fence && ability.definition == name("Candy Trail")
            })
            .unwrap();
        assert_eq!(ability.donor, donor_ref);
        act(&mut game, inherited_activation(ability));
        act(&mut game, Action::PayCosts { payment: BLUE });
        game.move_object(donor, Zone::Graveyard);
        game.move_object(donor, Zone::Battlefield);
        assert!(game.observe(player).inherited_abilities.is_empty());
        settle(&mut game);
        assert_eq!(game.counter_count(fence, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 0);
        game.state.priority = opponent;
        assert!(
            game.legal_actions()
                .contains(&ordinary_activation(donor, 0))
        );
    }
}

#[test]
fn a_chosen_planeswalker_loses_loyalty_and_mana_actions_but_only_mana_is_inherited() {
    let walker = name("Ajani, Caller of the Pride");
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &FENCE), (walker, &MANA_AND_LOYALTY)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let donor = put(
        &mut game,
        opponent,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    let donor_ref = game.object_ref(donor);
    game.add_counter(donor, CounterKind::Loyalty, 4);
    let fence = enter_fence(&mut game, player);
    act(&mut game, chosen(donor_ref));

    let mut opposition = game.clone();
    opposition.state.active = opponent;
    opposition.state.priority = opponent;
    reject(&mut opposition, ordinary_activation(donor, 1));
    let mana = Action::ActivateMana {
        card: donor,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: WHITE,
    };
    reject(&mut opposition, mana.clone());
    opposition.move_object(fence, Zone::Graveyard);
    assert!(opposition.legal_actions().contains(&mana));
    assert!(
        opposition
            .legal_actions()
            .contains(&ordinary_activation(donor, 1))
    );

    let abilities = game.observe(player).inherited_abilities;
    assert_eq!(abilities.len(), 1);
    let row = abilities[0];
    assert_eq!(row.donor, donor_ref);
    assert_eq!(row.ability, 0);
    game.state.objects[fence as usize].summoning_sick = false;
    game.state.players[player.index()].mana = [0; 6];
    let spell = put(&mut game, player, "Healer's Hawk", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::AnnounceInheritedMana {
            source: row.source,
            slot: row.slot,
            counter_payment: Counters::default(),
            production: WHITE,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(fence).tapped);
    assert!(!game.object_view(donor).tapped);
    crate::support::announce(&mut game, spell, &[]);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
}

#[test]
fn borrowed_equip_can_be_activated_but_only_equipment_can_attach_that_way() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FENCE)]);
    let player = Player::P1;
    let mut no_choices = scenario(player);
    put(&mut no_choices, player, "Forest", Zone::Battlefield);
    let fence = enter_fence(&mut no_choices, player);
    assert_eq!(no_choices.object_view(fence).zone, Zone::Battlefield);

    let mut game = scenario(player);
    let equipment = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let fence = enter_fence(&mut game, player);
    let equipment_ref = game.object_ref(equipment);
    act(&mut game, chosen(equipment_ref));
    let ability = game.observe(player).inherited_abilities[0];
    assert_eq!(ability.donor, equipment_ref);
    act(&mut game, inherited_activation(ability));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(fence).attached_to.is_none());
    assert!(game.object_view(equipment).attached_to.is_none());
    assert_eq!(stats(&game, recipient), (2, 2));
}
