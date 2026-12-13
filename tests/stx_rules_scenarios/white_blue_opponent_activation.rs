use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const NONLAND: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 0,
    relation: -1,
    other: false,
    nonland: true,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const COMBAT: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};
const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(NONLAND)),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CombatRestriction(0, COMBAT),
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],
    extras: &CardExtras {
        combat_restriction: Some(COMBAT),
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::OpponentBattlefieldAsSorcery,
            guard: ActivationGuard::Always,
            sorcery: true,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            targets: TargetPlan::NONE,
            cost: ActivationCost {
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::DestroySource],
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            targets: TargetPlan::NONE,
            cost: ActivationCost::ZERO,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};
const TAKE: CardRules = CardRules {
    effect: Effect::Spell(
        one(NONLAND),
        &[Instruction::GainControl {
            subject: Subject::Targets,
            controller: PlayerSet::Controller,
        }],
    ),
    ..CardRules::EMPTY
};
const PROTECT: CardRules = CardRules {
    effect: Effect::Spell(
        one(NONLAND),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    ),
    ..CardRules::EMPTY
};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn until_main(game: &mut Game, player: Player) {
    for _ in 0..64 {
        if game.state.active == player
            && game.state.step == Step::Main1
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("the next main phase did not arrive");
}

#[test]
fn only_the_opponent_in_their_main_phase_pays_with_their_own_sources_and_controls_the_ability() {
    let enchantment = Card::from_name("Minimus Containment").unwrap();
    let _rules = fixture_rules::activate(&[(enchantment, &AURA), (Card::Shock, &PROTECT)]);
    let owner = Player::P0;
    let payer = owner.other();
    let mut game = scenario(owner);
    game.state.step = Step::Main2;
    let red = spawn(&mut game, owner, Card::Mountain, Zone::Battlefield);
    let recipient = put(&mut game, payer, "Llanowar Elves", Zone::Battlefield);
    let first = spawn(&mut game, payer, Card::Forest, Zone::Battlefield);
    let second = spawn(&mut game, payer, Card::Forest, Zone::Battlefield);
    let third = spawn(&mut game, payer, Card::Forest, Zone::Hand);
    let aura = spawn(&mut game, owner, enchantment, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(recipient)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(recipient))
    );
    reject(&mut game, activate(aura, 0));
    assert!(game.legal_actions().contains(&activate(aura, 1)));
    act(&mut game, Action::Pass);
    reject(&mut game, activate(aura, 0));
    reject(&mut game, activate(aura, 1));
    until_main(&mut game, payer);
    reject(&mut game, activate(aura, 0));
    reject(&mut game, Action::TapMana { card: recipient });
    act(&mut game, Action::PlayLand { card: third });
    let mut nonempty = game.clone();
    let growth = put(&mut nonempty, payer, "Giant Growth", Zone::Hand);
    act(&mut nonempty, Action::TapMana { card: first });
    cast(&mut nonempty, growth, Some(Target::Card(recipient)));
    reject(&mut nonempty, activate(aura, 0));

    let base = game.snapshot();
    let declaration = activate(aura, 0);
    let at = game
        .legal_actions()
        .iter()
        .position(|a| a == &declaration)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(payer, indexed.revision(), at).unwrap();
    act(&mut game, declaration);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&base).unwrap();
    for forest in [first, second, third] {
        act(&mut game, Action::TapMana { card: forest });
    }
    pay(&mut game);
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.controller, payer);
    assert_eq!(packet.source.unwrap().object, game.object_ref(aura));
    assert!(packet.targets.is_empty());
    assert!(!game.object_view(red).tapped);
    let mut protected = game.clone();
    if protected.actor() != Some(owner) {
        act(&mut protected, Action::Pass);
    }
    let protection = spawn(&mut protected, owner, Card::Shock, Zone::Hand);
    act(&mut protected, Action::TapMana { card: red });
    cast(&mut protected, protection, Some(Target::Card(aura)));
    settle(&mut protected);
    assert_eq!(protected.object_view(aura).zone, Zone::Battlefield);
    reject(&mut protected, Action::TapMana { card: recipient });
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    act(&mut game, Action::TapMana { card: recipient });
    assert_ne!(indexed.snapshot(), game.snapshot());
}

#[test]
fn changing_control_switches_only_the_opponent_slot_and_blink_invalidates_its_origin() {
    let enchantment = Card::from_name("Minimus Containment").unwrap();
    let _rules = fixture_rules::activate(&[(enchantment, &AURA), (Card::Shock, &TAKE)]);
    let p = Player::P0;
    let actor = p.other();
    let mut game = scenario(p);
    let recipient = spawn(&mut game, actor, Card::GrizzlyBears, Zone::Battlefield);
    let aura = spawn(&mut game, p, enchantment, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(recipient)));
    settle(&mut game);
    reject(&mut game, activate(aura, 0));
    let take = spawn(&mut game, actor, Card::Shock, Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, take, Some(Target::Card(aura)));
    settle(&mut game);
    assert_eq!(game.object_view(aura).controller, actor);
    reject(&mut game, activate(aura, 1));
    let old = game.object_ref(aura);
    act(&mut game, activate(aura, 0));
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().controller, p);
    if game.actor() != Some(actor) {
        act(&mut game, Action::Pass);
    }
    let blink = put(&mut game, actor, "Scrollshift", Zone::Hand);
    cast(&mut game, blink, Some(Target::Card(aura)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let attach = Action::ChooseAuraAttachment {
        object: game.object_ref(recipient),
    };
    if game.legal_actions().contains(&attach) {
        act(&mut game, attach);
    }
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(aura), old);
    assert_eq!(game.object_view(aura).controller, p);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(recipient))
    );
    reject(&mut game, activate(aura, 0));
}
