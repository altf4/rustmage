//! Entry choices and selected-face spell costs use the normal action flow.
mod support;

use rustmage::{Card, CardName};
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const NAME_TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentNamedSpellTax(2),
            StaticAbilityFragment::NamedNonmanaActivationGenericIncrease(2),
        ],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CardNameAfterOpponentHand),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const TYPE_REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::SourceChosenCardType,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const TYPE_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(0, TYPE_REDUCTION)],
}];
const TYPE_DISCOUNT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: TYPE_GROUPS,
    extras: &CardExtras {
        static_ability_groups: TYPE_GROUPS,
        entry_choice: Some(EntryChoiceKind::NonlandNoncreatureCardType),
        cost_reductions: &[TYPE_REDUCTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const CLONE: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const fn activation(cost: ActivationCost, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost,
        targets: TargetPlan::NONE,
        program,
        sorcery: false,
        once_per_turn: false,
    }
}
const MIXED_ACTIVATIONS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        activation(
            ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 1, 0,
            ]))],
        ),
        activation(
            ActivationCost::ZERO,
            &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ),
    ],
    ..CardRules::EMPTY
};

fn reach_entry(game: &mut Game, card: CardId) {
    cast(game, card, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_name(name: &str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
    }
}

fn type_choice(kind: NoncreatureCardType) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CardType(kind),
    }
}

fn can_cast(game: &Game, id: CardId) -> bool {
    game.legal_actions().iter().any(|action| {
        matches!(action, Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == id)
    })
}

#[test]
fn chosen_name_taxes_only_opposing_casts_of_the_selected_face() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &NAME_TAX)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let provider = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let own = put(&mut game, player, "Picklock Prankster", Zone::Hand);
        let rival = put(&mut game, opponent, "Picklock Prankster", Zone::Hand);
        reach_entry(&mut game, provider);

        let look = game
            .observe(player)
            .entry_value
            .unwrap()
            .opponent_hand
            .unwrap();
        assert_eq!(look.iter().map(|view| view.id).collect::<Vec<_>>(), [rival]);
        assert!(
            game.observe(opponent)
                .entry_value
                .unwrap()
                .opponent_hand
                .is_none()
        );

        let name = choose_name("Free the Fae");
        let before = game.snapshot();
        let mut raw = game.clone();
        act(&mut raw, name.clone());
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == name)
            .unwrap();
        game.apply_index(player, game.revision(), index).unwrap();
        assert_eq!(game.snapshot(), raw.snapshot());
        game.restore(&before).unwrap();
        act(&mut game, name);

        let adventure = |card| Action::AnnounceAdventure { card };
        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
        assert!(game.legal_actions().contains(&adventure(own)));
        game.state.active = opponent;
        game.state.priority = opponent;
        game.state.players[opponent.index()].mana = [0, 1, 0, 0, 0, 1];

        assert!(can_cast(&game, rival));
        reject(&mut game, adventure(rival));
        let first = put(&mut game, opponent, "Forest", Zone::Battlefield);
        reject(&mut game, adventure(rival));
        let second = put(&mut game, opponent, "Forest", Zone::Battlefield);
        act(&mut game, adventure(rival));
        act(&mut game, Action::TapMana { card: first });
        act(&mut game, Action::TapMana { card: second });
        let cost = game.mana_payment_domain().unwrap();
        assert_eq!(cost.required, [0, 1, 0, 0, 0, 0]);
        assert_eq!(cost.generic, 3);

        let mut front_name = raw;
        front_name.restore(&before).unwrap();
        act(&mut front_name, choose_name("Picklock Prankster"));
        front_name.state.active = opponent;
        front_name.state.priority = opponent;
        front_name.state.players[opponent.index()].mana = [0, 1, 0, 0, 0, 1];
        assert!(!can_cast(&front_name, rival));
        assert!(front_name.legal_actions().contains(&adventure(rival)));
    }
}

#[test]
fn named_nonmana_activation_tax_applies_to_both_controllers_and_spares_mana() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &NAME_TAX),
        (Card::HillGiant, &MIXED_ACTIVATIONS),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let own = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let rival = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    reach_entry(&mut game, provider);
    act(&mut game, choose_name("Hill Giant"));

    for (controller, source) in [(player, own), (player.other(), rival)] {
        let mut branch = game.clone();
        branch.state.priority = controller;
        branch.state.players[controller.index()].mana = [0; 6];
        let nonmana = Action::AnnounceActivate {
            card: source,
            ability: 1,
            counter_payment: Counters::default(),
        };
        reject(&mut branch, nonmana.clone());
        choose(
            &mut branch,
            |action| matches!(action, Action::ActivateMana { card, ability: 0, .. } if *card == source),
        );
        assert_eq!(
            branch.state.players[controller.index()].mana,
            [0, 0, 0, 0, 1, 0]
        );
        reject(&mut branch, nonmana.clone());
        branch.state.players[controller.index()].mana[5] = 1;
        act(&mut branch, nonmana);
        assert_eq!(branch.mana_payment_domain().unwrap().generic, 2);
        pay(&mut branch);
    }
}

#[test]
fn copied_and_returned_type_discounts_make_fresh_public_choices() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TYPE_DISCOUNT),
        (Card::HillGiant, &CLONE),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let copy = put(&mut game, player, "Hill Giant", Zone::Hand);
    let own_artifact = put(&mut game, player, "Solemn Simulacrum", Zone::Hand);
    let rival_artifact = put(&mut game, opponent, "Solemn Simulacrum", Zone::Hand);
    let adventure = put(&mut game, player, "Picklock Prankster", Zone::Hand);
    reach_entry(&mut game, source);
    for viewer in [player, opponent] {
        let view = game.observe(viewer).entry_value.unwrap();
        assert_eq!(view.kind, EntryChoiceKind::NonlandNoncreatureCardType);
        assert!(view.opponent_hand.is_none());
    }
    let land = type_choice(NoncreatureCardType::Land);
    reject(&mut game, land);
    reject(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        },
    );
    act(&mut game, type_choice(NoncreatureCardType::Artifact));

    reach_entry(&mut game, copy);
    let object = game.object_ref(source);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(object),
        },
    );
    act(&mut game, type_choice(NoncreatureCardType::Instant));
    assert_eq!(
        game.object_view(source).entry_choice,
        Some(EntryChoiceValue::CardType(NoncreatureCardType::Artifact))
    );
    assert_eq!(
        game.object_view(copy).entry_choice,
        Some(EntryChoiceValue::CardType(NoncreatureCardType::Instant))
    );

    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
    assert!(can_cast(&game, own_artifact));
    let mut rival = game.clone();
    rival.state.active = opponent;
    rival.state.priority = opponent;
    rival.state.players[opponent.index()].mana = [0, 0, 0, 0, 0, 3];
    assert!(!can_cast(&rival, rival_artifact));

    let old = game.object_ref(source);
    let events = game.move_objects_raw(&[source], Zone::Hand);
    game.finish_zone_events(&events, &[]);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
    assert!(!can_cast(&game, own_artifact));
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    reach_entry(&mut game, source);
    act(&mut game, type_choice(NoncreatureCardType::Sorcery));
    assert_ne!(game.object_ref(source), old);
    assert_eq!(
        game.object_view(source).entry_choice,
        Some(EntryChoiceValue::CardType(NoncreatureCardType::Sorcery))
    );

    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    assert!(!can_cast(&game, adventure));
    act(&mut game, Action::AnnounceAdventure { card: adventure });
    let domain = game.mana_payment_domain().unwrap();
    assert_eq!(domain.generic, 0);
    assert_eq!(domain.required, [0, 1, 0, 0, 0, 0]);
    pay(&mut game);
}
