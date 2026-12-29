use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FRONT: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::NontokenSacrificedOrPermanentDiscarded(CastRelation::Opponent),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_if(OptionalCondition::EventCardCanReturnFromGraveyard, 1),
            Instruction::ReturnEventCard(ReturnSpec::YOUR_CONTROL),
        ],
    }],
    ..CardRules::EMPTY
};
const PAY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        sacrifice: true,
        ..ActivationCost::ZERO
    },
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[Instruction::gain_life(2)],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const VICTIM: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[PAY],
    ..CardRules::EMPTY
};
const BACK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::PLAYER),
            program: &[Instruction::SacrificeDiscardOrLoseLife {
                player: PlayerSet::Targeted,
                repetitions: AmountValue::Fixed(1),
                life: 3,
                exclude_target: false,
            }],
            ..PAY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Untap(Subject::Source)],
            ..PAY
        },
    ],
    ..CardRules::EMPTY
};
const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Discard {
            players: PlayerSet::Opponent,
            amount: DiscardAmount::Cards(AmountValue::Fixed(2)),
            remember: None,
        }],
    ),
    ..CardRules::EMPTY
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card::from_catalogue_id(5472), 1),
            Instruction::SacrificeOtherCreaturesRememberGraveyard,
        ],
    ),
    ..CardRules::EMPTY
};

const THROW: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        generic: 1,
        colored: [0, 0, 0, 1, 0, 0],
        mana_component: true,
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: one(TargetRule::Any),
    program: &[
        Instruction::DamageByObject {
            actor: DamageActor::Event(AmountValue::Fixed(3)),
            players: None,
        },
        Instruction::ReturnAttachmentGrantorToHand,
    ],
    ..PAY
};
const HAMMER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentIsLegendary,
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 3,
                        toughness: 0,
                    },
                    keywords: Keywords::NONE,
                },
            }],
        },
    ],
    extras: &CardExtras {
        attachment_activation_unattach_costs: &[0],
        ..CardExtras::EMPTY
    },
    activated: &[THROW],
    ..CardRules::EMPTY
};
const SELFFUNDING_HAMMER: CardRules = CardRules {
    activated: &[
        THROW,
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 1, 0, 1,
            ]))],
            ..PAY
        },
    ],
    ..HAMMER
};

fn hammer_setup(p: Player, owner: Player) -> (Game, CardId, CardId) {
    let mut g = scenario(p);
    let bearer = put(&mut g, owner, "Llanowar Elves", Zone::Battlefield);
    let hammer = put(&mut g, owner, "Barbed Batterfist", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(hammer), g.object_ref(bearer)));
    if owner != p {
        g.change_controller(g.object_ref(bearer), p);
        g.grant_keyword_effects(&[bearer], g.object_ref(bearer), Keywords::HASTE);
    }
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    (g, bearer, hammer)
}
fn throw_action(g: &Game, hammer: CardId) -> Action {
    Action::AnnounceAttachedAbility {
        grantor: g.object_ref(hammer),
        ability: 0,
    }
}

#[test]
fn the_wearer_targets_taps_and_unattaches_but_the_red_equipment_is_the_damage_source() {
    let _rules = fixture_rules::activate(&[(card("Barbed Batterfist"), &HAMMER)]);
    let p = Player::P1;
    let (mut g, bearer, hammer) = hammer_setup(p, p.other());
    let green = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let red = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let unprotected = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    g.grant_keyword_effects(&[green], g.object_ref(green), Keywords::PROTECTION_GREEN);
    g.grant_keyword_effects(&[red], g.object_ref(red), Keywords::PROTECTION_RED);
    let exact = g.object_ref(hammer);
    let announce = throw_action(&g, hammer);
    let mut other = g.clone();
    act(&mut other, Action::Pass);
    reject(&mut other, announce.clone());
    act(&mut g, announce);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(green),
        },
    );
    for (target, damage) in [(red, 0), (unprotected, 3)] {
        let mut branch = g.clone();
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        reject(&mut branch, Action::PayCosts { payment: [0; 6] });
        assert_eq!(
            branch.object_view(hammer).attached_to,
            Some(branch.object_ref(bearer))
        );
        owned(
            &mut branch,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 0, 1],
            },
        );
        assert_eq!(branch.state.players[p.index()].mana, [0; 6]);
        assert!(branch.object_view(bearer).tapped);
        assert!(!branch.object_view(hammer).tapped);
        assert_eq!(branch.object_view(hammer).attached_to, None);
        assert_eq!(
            branch.state.stack[0].source.unwrap().object,
            branch.object_ref(bearer)
        );
        settle(&mut branch);
        assert_eq!(branch.object_view(target).damage, damage);
        assert_eq!(branch.object_view(hammer).zone, Zone::Hand);
        assert_eq!(branch.object_view(hammer).owner, p.other());
        let hit = branch
            .observe(p)
            .permanent_damage_history
            .into_iter()
            .find(|row| row.source == exact);
        assert_eq!(
            hit.map(|row| (row.amount, row.source_controllers)),
            (damage > 0).then_some((3, 1 << p.other().index()))
        );
    }
}

#[test]
fn illegal_targets_leave_the_equipment_detached_and_departure_preserves_the_dealers_last_qualities()
{
    let _rules = fixture_rules::activate(&[(card("Barbed Batterfist"), &HAMMER)]);
    let p = Player::P0;
    let (mut g, _, hammer) = hammer_setup(p, p.other());
    let target = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    let grantor = g.object_ref(hammer);
    let announce = throw_action(&g, hammer);
    act(&mut g, announce);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut g);
    let mut fizzled = g.clone();
    let bounce = put(&mut fizzled, p.other(), "Unsummon", Zone::Hand);
    if fizzled.actor() != Some(p.other()) {
        act(&mut fizzled, Action::Pass);
    }
    cast(&mut fizzled, bounce, Some(Target::Card(target)));
    settle(&mut fizzled);
    assert_eq!(fizzled.object_view(hammer).zone, Zone::Battlefield);
    assert!(fizzled.object_view(hammer).attached_to.is_none());

    g.grant_keyword_effects(&[hammer], g.object_ref(hammer), Keywords::LIFELINK);
    let destroy = put(&mut g, p.other(), "Disenchant", Zone::Hand);
    if g.actor() != Some(p.other()) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, destroy, Some(Target::Card(hammer)));
    settle(&mut g);
    assert_eq!(g.object_view(hammer).zone, Zone::Graveyard);
    assert_eq!(g.object_view(target).damage, 3);
    assert_eq!(g.state.players[p.other().index()].life, 23);
    assert!(
        g.observe(p)
            .permanent_damage_history
            .iter()
            .any(|row| row.source == grantor && row.amount == 3)
    );
}

#[test]
fn projected_payment_keeps_the_granting_equipment_available_to_unattach() {
    let _rules = fixture_rules::activate(&[(card("Barbed Batterfist"), &SELFFUNDING_HAMMER)]);
    let p = Player::P1;
    let (mut g, bearer, hammer) = hammer_setup(p, p);
    let activation = throw_action(&g, hammer);
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, activation.clone());
    let mountain = put(&mut g, p, "Mountain", Zone::Battlefield);
    let island = put(&mut g, p, "Island", Zone::Battlefield);
    act(&mut g, activation);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::ActivateMana {card, ability: 1, ..} if *card == hammer))
    );
    act(&mut g, Action::TapMana { card: mountain });
    act(&mut g, Action::TapMana { card: island });
    pay(&mut g);
    assert!(g.object_view(bearer).tapped);
    assert!(g.object_view(hammer).attached_to.is_none());
    settle(&mut g);
    assert_eq!(g.object_view(hammer).zone, Zone::Hand);
    assert_eq!(g.state.players[p.other().index()].life, 17);
}

#[test]
fn the_equipped_legends_bonus_ends_with_the_paid_unattach_and_a_different_bearer_can_receive_it() {
    let _rules = fixture_rules::activate(&[(card("Barbed Batterfist"), &HAMMER)]);
    let p = Player::P0;
    let (mut g, ordinary, hammer) = hammer_setup(p, p);
    assert_eq!(stats(&g, ordinary), (1, 1));
    let legend = put(&mut g, p, "Bristly Bill, Spine Sower", Zone::Battlefield);
    let initial = stats(&g, legend);
    assert!(g.attach_equipment(g.object_ref(hammer), g.object_ref(legend)));
    assert_eq!(stats(&g, legend), (initial.0 + 3, initial.1));
    let announcement = throw_action(&g, hammer);
    g.state.objects[legend as usize].summoning_sick = true;
    reject(&mut g, announcement.clone());
    g.grant_keyword_effects(&[legend], g.object_ref(legend), Keywords::HASTE);
    act(&mut g, announcement);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pay(&mut g);
    assert_eq!(stats(&g, legend), initial);
    assert!(g.attach_equipment(g.object_ref(hammer), g.object_ref(ordinary)));
    settle(&mut g);
    assert_eq!(g.object_view(hammer).zone, Zone::Hand);
    assert_eq!(g.state.players[p.other().index()].life, 17);
}

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn activate(source: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability,
        counter_payment: Counters::default(),
    }
}
fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn owned(g: &mut Game, action: Action) {
    let saved = g.snapshot();
    let mut branch = g.clone();
    let view = g.observe(g.actor().unwrap());
    let index = view.actions.iter().position(|a| *a == action).unwrap();
    branch
        .apply_index(g.actor().unwrap(), view.revision, index)
        .unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), branch.snapshot());
    branch.restore(&saved).unwrap();
    act(&mut branch, action);
    assert_eq!(g.snapshot(), branch.snapshot());
}
fn discard_two(g: &mut Game, p: Player, first: CardId, second: CardId) {
    let spell = put(g, p, "Opt", Zone::Hand);
    cast(g, spell, None);
    pair(g);
    assert!(g.observe(p).actions.is_empty());
    act(g, Action::Discard { card: first });
    act(g, Action::Discard { card: second });
}
fn lantern(g: &mut Game, source: CardId, target: Player) {
    act(g, activate(source, 0));
    act(
        g,
        Action::ChooseTarget {
            target: Target::Player(target),
        },
    );
    pay(g);
    pair(g);
}

#[test]
fn the_activator_can_sacrifice_a_stolen_card_and_tergrid_resolves_above_the_payment() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &FRONT), (Card::GrizzlyBears, &VICTIM)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let god = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let stolen = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        g.change_controller(g.object_ref(stolen), p.other());
        act(&mut g, Action::Pass);
        act(&mut g, activate(stolen, 0));
        pay(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        assert_eq!(g.state.stack[0].controller, p.other());
        let trigger = &g.state.stack[1];
        assert_eq!(trigger.source.unwrap().id, god);
        assert_eq!(
            trigger.return_link.as_ref().unwrap().object,
            g.object_ref(stolen)
        );
        assert_eq!(g.object_view(stolen).owner, p);
        assert_eq!(g.object_view(stolen).zone, Zone::Graveyard);
        let mut reentered = g.clone();
        reentered.move_object(stolen, Zone::Exile);
        reentered.move_object(stolen, Zone::Graveyard);
        settle(&mut reentered);
        assert_eq!(reentered.object_view(stolen).zone, Zone::Graveyard);
        assert_eq!(reentered.state.players[p.other().index()].life, 22);
        pair(&mut g);
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        settle(&mut decline);
        assert_eq!(decline.object_view(stolen).zone, Zone::Graveyard);
        owned(&mut g, Action::ChooseOptional { accept: true });
        assert_eq!(g.object_view(stolen).zone, Zone::Battlefield);
        assert_eq!(g.object_view(stolen).controller, p);
        assert_eq!(g.state.players[p.other().index()].life, 20);
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 22);
    }
}

#[test]
fn the_discard_preserves_each_public_permanent_arrival_and_returns_an_aura_without_targeting() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FRONT), (card("Opt"), &DISCARD)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let recipient = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.grant_keyword_effects(&[recipient], g.object_ref(recipient), Keywords::HEXPROOF);
    let aura = put(&mut g, p.other(), "Pacifism", Zone::Hand);
    let instant = put(&mut g, p.other(), "Shock", Zone::Hand);
    discard_two(&mut g, p, instant, aura);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(
        g.state.stack[0].return_link.as_ref().unwrap().object,
        g.object_ref(aura)
    );
    pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.actor(), Some(p));
    let object = g.object_ref(recipient);
    owned(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
    assert_eq!(g.object_view(aura).controller, p);
    assert_eq!(g.object_view(aura).owner, p.other());
    assert_eq!(g.object_view(instant).zone, Zone::Graveyard);
}

#[test]
fn a_lost_observer_sees_each_opposing_nontoken_once_and_the_two_returns_are_independent() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FRONT), (card("Opt"), &SWEEP)]);
    let p = Player::P1;
    let mut g = scenario(p.other());
    let god = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let friendly = put(&mut g, p, "Healer's Hawk", Zone::Battlefield);
    let a = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p.other(), "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    pair(&mut g);
    for id in [god, friendly, a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 2);
    assert!(
        g.state
            .stack
            .iter()
            .all(|t| t.return_link.as_ref().unwrap().controller == p)
    );
    let ids: Vec<_> = g
        .state
        .stack
        .iter()
        .map(|t| t.return_link.as_ref().unwrap().object.card)
        .collect();
    assert!(ids.contains(&a) && ids.contains(&b));
    pair(&mut g);
    owned(&mut g, Action::ChooseOptional { accept: true });
    pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: false });
    settle(&mut g);
    assert_eq!(g.object_view(ids[1]).controller, p);
    assert_eq!(g.object_view(ids[1]).zone, Zone::Battlefield);
    assert_eq!(g.object_view(ids[0]).zone, Zone::Graveyard);
}

#[test]
fn a_discarded_land_aura_without_an_attachment_never_offers_an_impossible_return() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FRONT), (card("Opt"), &DISCARD)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, p.other(), "New Horizons", Zone::Hand);
    let spell = put(&mut g, p.other(), "Shock", Zone::Hand);
    discard_two(&mut g, p, aura, spell);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn a_replaced_sacrifice_or_public_discard_triggers_but_exile_is_never_a_return_source() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &FRONT),
        (Card::GrizzlyBears, &VICTIM),
        (card("Opt"), &DISCARD),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Rest in Peace", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    act(&mut g, Action::Pass);
    act(&mut g, activate(enemy, 0));
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    assert!(g.state.stack[1].return_link.is_none());
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
    let land = put(&mut g, p.other(), "Island", Zone::Hand);
    let spell = put(&mut g, p.other(), "Shock", Zone::Hand);
    discard_two(&mut g, p, land, spell);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].return_link.is_none());
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
}

#[test]
fn the_lanterns_target_chooses_a_nonland_sacrifice_any_discard_or_life_loss_and_can_be_its_controller()
 {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &BACK)]);
    let p = Player::P0;
    for target in [p, p.other()] {
        let mut g = scenario(p);
        let light = put(&mut g, p, "Short Bow", Zone::Battlefield);
        let land = put(&mut g, target, "Island", Zone::Battlefield);
        let creature = put(&mut g, target, "Bear Cub", Zone::Battlefield);
        let hand = put(&mut g, target, "Forest", Zone::Hand);
        lantern(&mut g, light, target);
        assert_eq!(g.actor(), Some(target));
        assert!(g.observe(target.other()).effect_choice.is_none());
        assert!(
            !g.observe(target.other())
                .objects
                .iter()
                .any(|o| o.id == hand)
        );
        let invalid = g.object_ref(land);
        reject(&mut g, Action::Sacrifice { object: invalid });
        let mut discard = g.clone();
        owned(&mut discard, Action::Discard { card: hand });
        assert_eq!(discard.object_view(hand).zone, Zone::Graveyard);
        assert_eq!(discard.state.players[target.index()].life, 20);
        let mut decline = g.clone();
        decline.state.players[target.index()].life = 1;
        owned(&mut decline, Action::DeclineEffectPayment);
        assert!(decline.outcome().is_some());
        let paid = g.object_ref(creature);
        owned(&mut g, Action::Sacrifice { object: paid });
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        assert!(g.object_view(light).tapped);
        assert_eq!(g.state.players[target.index()].life, 20);
        if g.actor() != Some(p) {
            act(&mut g, Action::Pass)
        }
        act(&mut g, activate(light, 1));
        pay(&mut g);
        settle(&mut g);
        assert!(!g.object_view(light).tapped);
        lantern(&mut g, light, target);
        act(&mut g, Action::DeclineEffectPayment);
        assert_eq!(g.state.players[target.index()].life, 17);
    }
}
