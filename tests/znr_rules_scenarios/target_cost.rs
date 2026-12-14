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
