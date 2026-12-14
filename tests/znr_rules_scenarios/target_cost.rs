use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TAX_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::OpponentSpellsTargetingSourceGenericCost(2)],
}];
const TAX: CardRules = CardRules {
    effect: Effect::Creature(0, 17),
    static_groups: TAX_GROUPS,
    extras: &CardExtras {
        static_ability_groups: TAX_GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const REPEATED_TARGET: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[Instruction::GainLife(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};
const ACT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        targets: one(TargetRule::Creature),
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};
fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
fn twin(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|next| *next == action)
        .unwrap();
    let mut branch = game.clone();
    branch.apply_index(actor, branch.revision(), index).unwrap();
    act(game, action.clone());
    assert_eq!(branch.snapshot(), game.snapshot());
    branch.restore(&before).unwrap();
    act(&mut branch, action);
    assert_eq!(branch.snapshot(), game.snapshot());
}

#[test]
fn a_spell_pays_once_per_opposing_targeted_source_across_independent_target_clauses() {
    let p = Player::P0;
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &TAX), (Card::Shock, &REPEATED_TARGET)]);
    let mut root = scenario(p);
    let mine = spawn(&mut root, p, Card::HillGiant, Zone::Battlefield);
    let first = spawn(&mut root, p.other(), Card::HillGiant, Zone::Battlefield);
    let second = spawn(&mut root, p.other(), Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut root, p, Card::Shock, Zone::Hand);
    root.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    act(&mut root, Action::AnnounceCast { card: spell });
    let mut own = root.clone();
    act(&mut own, target(mine));
    act(&mut own, target(mine));
    assert_eq!(own.mana_payment_domain().unwrap().generic, 0);
    pay(&mut own);
    assert_eq!(own.state.players[p.index()].mana[5], 2);
    twin(&mut root, target(first));
    reject(&mut root, target(second));
    assert!(root.legal_actions().contains(&target(mine)));
    twin(&mut root, target(first));
    assert_eq!(root.mana_payment_domain().unwrap().generic, 2);
    pay(&mut root);
    assert_eq!(root.state.players[p.index()].mana, [0; 6]);
    settle(&mut root);
    assert_eq!(root.state.players[p.index()].life, 21);
}

#[test]
fn projected_mana_pays_two_distinct_sources_and_an_activated_ability_pays_neither() {
    let p = Player::P1;
    let artifact = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &TAX),
        (Card::Shock, &REPEATED_TARGET),
        (artifact, &ACT),
    ]);
    let mut game = scenario(p);
    let first = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let second = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    let device = spawn(&mut game, p, artifact, Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::AnnounceActivate {
            card: device,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, target(first));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
    game.state.players[p.index()].mana[5] = 3;
    let forest = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, target(first));
    twin(&mut game, target(second));
    act(&mut game, Action::TapMana { card: forest });
    assert_eq!(game.mana_payment_domain().unwrap().generic, 4);
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 23);
}

const DISCOUNT: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::ControllerGraveyardCardsAtLeast(8),
    },
    discount: ManaCost {
        colored: [0; 6],
        generic: 3,
    },
};
const DOMINATION: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::Creature,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Controller,
        }],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(0, DISCOUNT)],
    }],
    extras: &CardExtras {
        x_symbols: 1,
        target_cost_reduction: Some(&DISCOUNT),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const GRAVE_CARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const RETURN_ONE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(GRAVE_CARD),
        program: &[Instruction::ReturnToHand],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const PERMIT: CardRules = CardRules {
    effect: Effect::Spell(
        one(GRAVE_CARD),
        &[Instruction::GrantTargetedGraveyardCastWithExileReplacement],
    ),
    ..CardRules::EMPTY
};

#[test]
fn an_exact_x_prices_the_selected_controller_and_retains_sparse_affordable_values() {
    let p = Player::P0;
    let spell_card = Card::from_name("Even the Score").unwrap();
    let device_card = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(spell_card, &DOMINATION), (device_card, &RETURN_ONE)]);
    let mut root = scenario(p);
    let spell = spawn(&mut root, p, spell_card, Zone::Hand);
    let friendly = spawn(&mut root, p, Card::HillGiant, Zone::Battlefield);
    let opposing = spawn(&mut root, p.other(), Card::HillGiant, Zone::Battlefield);
    let two = spawn(&mut root, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let device = spawn(&mut root, p, device_card, Zone::Battlefield);
    for _ in 0..7 {
        spawn(&mut root, p, Card::Forest, Zone::Graveyard);
        spawn(&mut root, p.other(), Card::Forest, Zone::Graveyard);
    }
    root.state.players[p.index()].mana = [0, 3, 0, 0, 0, 1];
    reject(&mut root, Action::AnnounceCast { card: spell });
    let eighth = spawn(&mut root, p.other(), Card::Forest, Zone::Graveyard);
    let mut missing_blue = root.clone();
    missing_blue.state.players[p.index()].mana = [0, 2, 0, 0, 0, 9];
    reject(&mut missing_blue, Action::AnnounceCast { card: spell });
    twin(&mut root, Action::AnnounceCast { card: spell });
    assert_eq!(
        root.x_choice().unwrap().intervals,
        vec![
            XInterval {
                minimum: 2,
                maximum: 2
            },
            XInterval {
                minimum: 4,
                maximum: 4
            }
        ]
    );
    reject(&mut root, Action::ChooseX { value: 3 });
    twin(&mut root, Action::ChooseX { value: 4 });
    reject(&mut root, target(friendly));
    reject(&mut root, target(two));
    twin(&mut root, target(opposing));
    let payment = root.mana_payment_domain().unwrap();
    assert_eq!(payment.generic, 1);
    assert_eq!(payment.required, [0, 3, 0, 0, 0, 0]);
    pay(&mut root);
    assert_eq!(root.state.players[p.index()].mana, [0; 6]);
    act(
        &mut root,
        Action::AnnounceActivate {
            card: device,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut root, target(eighth));
    if matches!(root.state.pending, Pending::PayCosts { .. }) {
        pay(&mut root);
    }
    settle(&mut root);
    assert_eq!(root.object_view(eighth).zone, Zone::Hand);
    assert_eq!(root.object_view(opposing).controller, p);
    assert_eq!(root.object_view(two).controller, p.other());
}

#[test]
fn a_graveyard_cast_leaves_before_its_target_controllers_cards_are_counted() {
    let p = Player::P1;
    let spell_card = Card::from_name("Even the Score").unwrap();
    let permit_card = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell_card, &DOMINATION), (permit_card, &PERMIT)]);
    let mut root = scenario(p);
    let spell = spawn(&mut root, p, spell_card, Zone::Graveyard);
    let friendly = spawn(&mut root, p, Card::HillGiant, Zone::Battlefield);
    let permit = spawn(&mut root, p, permit_card, Zone::Hand);
    cast(&mut root, permit, Some(Target::Card(spell)));
    settle(&mut root);
    for _ in 0..6 {
        spawn(&mut root, p, Card::Forest, Zone::Graveyard);
    }
    let grant = root.observe(p).paid_graveyard_cast_permissions[0].id;
    let route = Action::AnnounceGraveyardPaid {
        object: root.object_ref(spell),
        permission: grant,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    root.state.players[p.index()].mana = [0, 3, 0, 0, 0, 1];
    reject(&mut root, route.clone());
    spawn(&mut root, p, Card::Forest, Zone::Graveyard);
    twin(&mut root, route);
    assert_eq!(
        root.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 4,
            maximum: 4
        }]
    );
    act(&mut root, Action::ChooseX { value: 4 });
    act(&mut root, target(friendly));
    pay(&mut root);
    settle(&mut root);
    assert_eq!(root.object_view(spell).zone, Zone::Exile);
    assert_eq!(root.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn an_opposing_target_surcharge_combines_with_its_controllers_graveyard_discount() {
    let p = Player::P0;
    let spell_card = Card::from_name("Even the Score").unwrap();
    let _rules = fixture_rules::activate(&[(spell_card, &DOMINATION), (Card::HillGiant, &TAX)]);
    let mut root = scenario(p);
    let source = spawn(&mut root, p.other(), Card::HillGiant, Zone::Battlefield);
    let spell = spawn(&mut root, p, spell_card, Zone::Hand);
    for _ in 0..8 {
        spawn(&mut root, p.other(), Card::Forest, Zone::Graveyard);
    }
    root.state.players[p.index()].mana = [0, 3, 0, 0, 0, 2];
    reject(&mut root, Action::AnnounceCast { card: spell });
    let land = spawn(&mut root, p, Card::Forest, Zone::Battlefield);
    act(&mut root, Action::AnnounceCast { card: spell });
    act(&mut root, Action::ChooseX { value: 4 });
    act(&mut root, target(source));
    act(&mut root, Action::TapMana { card: land });
    assert_eq!(root.mana_payment_domain().unwrap().generic, 3);
    pay(&mut root);
    settle(&mut root);
    assert_eq!(root.object_view(source).controller, p);
}
