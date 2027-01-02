//! Follow exact attachment links through control, movement and replacement.
use crate::{
    flows::start_step,
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand};
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

const CURSE: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::PERMANENT,
        predicate: &TargetPredicate::Subtype("Equipment"),
    })),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::EnchantedEquipmentHasCreature,
            event: &TriggerCondition::YOUR_UPKEEP,
        },
        &[Instruction::DestroyEnchantedEquipmentBearer],
    )],
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Equipment"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn enchanted() -> (Game, CardId, CardId, CardId) {
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Bear Cub", Battlefield);
    let other = put(&mut g, P, "Ornithopter", Battlefield);
    let gear = put(&mut g, Q, "Bonesplitter", Battlefield);
    let aura = put(&mut g, P, "Dark Favor", Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    for id in [body, other] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    aim(&mut g, Target::Card(gear));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(gear)));
    (g, aura, gear, body)
}

fn upkeep(g: &mut Game, gear: CardId, body: CardId) {
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(body)));
    start_step(g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].targets.is_empty());
    assert_eq!(g.state.stack[0].controller, P);
}

#[test]
fn only_the_auras_upkeep_and_a_live_creature_bearer_can_create_the_trigger() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Dark Favor").unwrap(), &CURSE)]);
    let (mut g, aura, gear, body) = enchanted();
    let mut empty = g.clone();
    start_step(&mut empty, Step::Upkeep);
    assert!(empty.state.stack.is_empty());
    assert!(empty.attach_equipment(empty.object_ref(gear), empty.object_ref(body)));
    assert!(empty.state.stack.is_empty());
    let mut theirs = g.clone();
    assert!(theirs.attach_equipment(theirs.object_ref(gear), theirs.object_ref(body)));
    theirs.state.active = Q;
    start_step(&mut theirs, Step::Upkeep);
    assert!(theirs.state.stack.is_empty());
    upkeep(&mut g, gear, body);
    let mut detached = g.clone();
    assert!(detached.unattach(detached.object_ref(gear)));
    settle(&mut detached);
    assert!(detached.on_battlefield(body));
    let mut protected = g.clone();
    protected.state.objects[body as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    settle(&mut protected);
    assert!(protected.on_battlefield(body));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.object_view(body).zone, Graveyard);
    assert_eq!(g.object_view(gear).attached_to, None);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(gear)));
}

#[test]
fn the_last_enchanted_equipment_must_be_exact_but_the_bearer_can_change() {
    let _fixture = fixture_rules::activate(&[(Card::from_name("Dark Favor").unwrap(), &CURSE)]);
    let (mut g, aura, gear, body) = enchanted();
    let other = put(&mut g, Q, "Hill Giant", Battlefield);
    g.state.objects[other as usize].gained_keywords = Keywords::HEXPROOF;
    let new_gear = put(&mut g, P, "Bonesplitter", Battlefield);
    assert!(g.attach_equipment(g.object_ref(new_gear), g.object_ref(other)));
    upkeep(&mut g, gear, body);
    for aura_gone in [false, true] {
        let mut changed = g.clone();
        if aura_gone {
            changed.move_object(aura, Graveyard);
        }
        assert!(changed.attach_equipment(changed.object_ref(gear), changed.object_ref(other)));
        settle(&mut changed);
        assert!(changed.on_battlefield(body));
        assert_eq!(changed.object_view(other).zone, Graveyard);

        let mut moved = g.clone();
        moved.reattach_battlefield_aura(moved.object_ref(aura), moved.object_ref(new_gear));
        if aura_gone {
            moved.move_object(aura, Graveyard);
        }
        settle(&mut moved);
        assert!(moved.on_battlefield(body));
        assert_eq!(moved.object_view(other).zone, Graveyard);
    }

    // A new Aura at the same card ID cannot redirect an old trigger.
    let mut blink = g.clone();
    blink.move_object(aura, Exile);
    blink.move_object(aura, Battlefield);
    blink.reattach_battlefield_aura(blink.object_ref(aura), blink.object_ref(new_gear));
    settle(&mut blink);
    assert!(blink.on_battlefield(other));
    assert_eq!(blink.object_view(body).zone, Graveyard);

    // Re-equipping a new incarnation of the same card doesn't repair the lost link.
    g.move_object(aura, Graveyard);
    g.move_object(gear, Exile);
    g.move_object(gear, Battlefield);
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(other)));
    settle(&mut g);
    assert!(g.on_battlefield(body));
    assert!(g.on_battlefield(other));
}

const PREVENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventChosenSourceDamageThisTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn the_upkeep_trigger_keeps_the_exact_departed_equipment_as_a_damage_source() {
    let _fixture = fixture_rules::activate(&[
        (Card::from_name("Dark Favor").unwrap(), &CURSE),
        (Card::Shock, &PREVENT),
    ]);
    let (mut g, aura, gear, body) = enchanted();
    let bounce = put(&mut g, P, "Disperse", Hand);
    let destroy = put(&mut g, P, "Smelt", Hand);
    let shield = put(&mut g, P, "Shock", Hand);
    upkeep(&mut g, gear, body);
    let equipment = g.object_ref(gear);
    cast(&mut g, bounce, Some(Target::Card(aura)));
    passes(&mut g);
    assert_eq!(g.object_view(aura).zone, Hand);
    cast(&mut g, destroy, Some(Target::Card(gear)));
    passes(&mut g);
    assert_eq!(g.object_view(gear).zone, Graveyard);
    assert_eq!(g.state.stack.len(), 1);
    let graveyard = g.object_ref(gear);
    assert_ne!(equipment, graveyard);

    // CR 609.7a allows the object referenced by the trigger, only while
    // that trigger is pending. The card in the graveyard is a new object.
    for pending in [false, true] {
        let mut line = g.clone();
        if !pending {
            settle(&mut line);
        }
        cast(&mut line, shield, None);
        passes(&mut line);
        let choices = line.observe(P).damage_source_choice.unwrap().candidates;
        assert_eq!(choices.contains(&equipment), pending);
        reject(&mut line, Action::ChooseDamageSource { source: graveyard });
        let action = Action::ChooseDamageSource { source: equipment };
        if pending {
            branch(&mut line, action);
            settle(&mut line);
            assert!(line.on_battlefield(body));
        } else {
            reject(&mut line, action);
        }
    }
}

#[test]
fn a_phased_out_aura_refers_to_its_last_equipment_after_moving_in_response() {
    let _fixture = fixture_rules::activate(&[
        (Card::from_name("Dark Favor").unwrap(), &CURSE),
        (Card::Shock, &PREVENT),
    ]);
    let (mut g, aura, gear, body) = enchanted();
    let next = put(&mut g, P, "Rabbit Battery", Battlefield);
    let shield = put(&mut g, P, "Shock", Hand);
    upkeep(&mut g, gear, body);
    let old = g.object_ref(gear);
    let latest = g.object_ref(next);
    g.reattach_battlefield_aura(g.object_ref(aura), latest);
    assert_eq!(g.object_view(aura).attached_to, Some(latest));
    g.phase_out_batch(&[aura]);
    assert_eq!(g.object_view(aura).zone, Zone::PhasedOut);
    for id in [gear, next] {
        g.move_object(id, Graveyard);
    }
    cast(&mut g, shield, None);
    passes(&mut g);
    let choices = g.observe(P).damage_source_choice.unwrap().candidates;
    assert!(choices.contains(&latest));
    assert!(!choices.contains(&old));
    reject(&mut g, Action::ChooseDamageSource { source: old });
    branch(&mut g, Action::ChooseDamageSource { source: latest });
    settle(&mut g);
    assert!(g.on_battlefield(body));
}

const TOKEN: Card = Card::DrakeToken;
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::kinds(ENCHANTMENT_KIND)),
        &[
            Instruction::CreateTokensScaledRememberEntrants {
                token: TOKEN,
                amount: AmountValue::SourcePower,
                tapped: false,
            },
            Instruction::MayAttachEnteringAuraToRememberedEntrant,
        ],
    )],
    ..CardRules::EMPTY
};
const HEXPROOF: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HEXPROOF,
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    keywords: Keywords::PROTECTION_WHITE,
    ..HEXPROOF
};

fn enter_aura(g: &mut Game) -> (CardId, CardId) {
    let host = put(g, Q, "Bear Cub", Battlefield);
    let aura = put(g, P, "Pacifism", Hand);
    cast(g, aura, Some(Target::Card(host)));
    passes(g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].entering_object, Some(g.object_ref(aura)));
    assert!(g.state.stack[0].targets.is_empty());
    (aura, host)
}

fn tokens(g: &Game) -> Vec<ObjectRef> {
    g.observe(P)
        .objects
        .iter()
        .filter(|o| o.card == TOKEN && o.zone == Battlefield)
        .map(|o| o.reference)
        .collect()
}

#[test]
fn only_actual_new_entrants_are_offered_and_the_aura_can_move_once_or_stay() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER), (TOKEN, &HEXPROOF)]);
    for doubled in [false, true] {
        let mut g = scenario(P);
        let old = spawn(&mut g, P, TOKEN, Battlefield);
        if doubled {
            put(&mut g, P, "Doubling Season", Battlefield);
        }
        let source = spawn(&mut g, P, Card::HillGiant, Battlefield);
        let (aura, host) = enter_aura(&mut g);
        // Hexproof against the Aura's new controller does not prevent attachment.
        g.change_controller(g.object_ref(aura), Q);
        g.move_object(source, Graveyard);
        passes(&mut g);
        let candidates: Vec<_> = tokens(&g).into_iter().filter(|r| r.card != old).collect();
        assert_eq!(candidates.len(), if doubled { 2 } else { 1 });
        assert_eq!(g.actor(), Some(P));
        for viewer in [P, Q] {
            let offer = g.observe(viewer).effect_choice.unwrap();
            assert_eq!(
                offer.kind,
                EffectChoiceKind::EnteringAuraRecipient {
                    aura: g.object_ref(aura)
                }
            );
            assert!(offer.optional);
            assert_eq!(offer.candidates, candidates);
        }
        let old = g.object_ref(old);
        reject(&mut g, Action::ChooseEffectObject { object: old });
        reject(&mut g, Action::ChooseOptional { accept: true });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(candidates[0].card),
            },
        );
        for &object in &candidates {
            assert!(g.keywords(object.card).contains(Keywords::HEXPROOF));
            let mut stale = g.clone();
            stale.move_object(object.card, Exile);
            reject(&mut stale, Action::ChooseEffectObject { object });
            let mut selected = g.clone();
            branch(&mut selected, Action::ChooseEffectObject { object });
            settle(&mut selected);
            assert_eq!(selected.object_view(aura).attached_to, Some(object));
            assert_eq!(selected.object_view(aura).controller, Q);
            assert!(selected.observe(P).effect_choice.is_none());
        }
        branch(&mut g, Action::ChooseOptional { accept: false });
        settle(&mut g);
        assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
    }
}

#[test]
fn a_missing_or_illegal_aura_recipient_skips_the_offer_but_retains_actual_tokens() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER)]);
    let mut root = scenario(P);
    let source = spawn(&mut root, P, Card::HillGiant, Battlefield);
    let mut no_targets = root.clone();
    no_targets.state.objects[source as usize].gained_keywords = Keywords::PROTECTION_WHITE;
    let spell = put(&mut no_targets, P, "Pacifism", Hand);
    reject(&mut no_targets, Action::AnnounceCast { card: spell });
    assert!(tokens(&no_targets).is_empty());

    for name in ["Wild Growth", "Leyline of the Void"] {
        let mut g = root.clone();
        let land = put(&mut g, Q, "Forest", Battlefield);
        let card = put(&mut g, P, name, Hand);
        cast(
            &mut g,
            card,
            (name == "Wild Growth").then_some(Target::Card(land)),
        );
        settle(&mut g);
        assert_eq!(tokens(&g).len(), 1);
        assert!(g.observe(P).effect_choice.is_none());
        if name == "Wild Growth" {
            assert_eq!(g.object_view(card).attached_to, Some(g.object_ref(land)));
        }
    }
    let mut opposing = scenario(Q);
    spawn(&mut opposing, P, Card::HillGiant, Battlefield);
    let foreign = put(&mut opposing, Q, "Pacifism", Hand);
    let host = put(&mut opposing, P, "Bear Cub", Battlefield);
    cast(&mut opposing, foreign, Some(Target::Card(host)));
    settle(&mut opposing);
    assert!(tokens(&opposing).is_empty());

    let (aura, host) = enter_aura(&mut root);
    for blink in [false, true] {
        let mut g = root.clone();
        g.move_object(aura, Exile);
        if blink {
            g.move_object(aura, Battlefield);
            g.reattach_battlefield_aura(g.object_ref(aura), g.object_ref(host));
            // The new incarnation generates its own trigger. Decline only that
            // move so the first trigger must leave this Aura where it is.
            g.prepare_triggers();
            assert_eq!(g.state.stack.len(), 2);
            assert_eq!(g.state.stack[1].entering_object, Some(g.object_ref(aura)));
            assert_ne!(g.state.stack[0].entering_object, Some(g.object_ref(aura)));
            passes(&mut g);
            let offer = g.observe(P).effect_choice.unwrap();
            assert_eq!(
                offer.kind,
                EffectChoiceKind::EnteringAuraRecipient {
                    aura: g.object_ref(aura)
                }
            );
            assert_eq!(offer.candidates, tokens(&g));
            branch(&mut g, Action::ChooseOptional { accept: false });
        }
        settle(&mut g);
        assert_eq!(tokens(&g).len(), if blink { 2 } else { 1 });
        if blink {
            assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
        }
    }
    root.add_counter(source, CounterKind::MinusOne, 1);
    settle(&mut root);
    assert!(tokens(&root).is_empty());
    assert_eq!(
        root.object_view(aura).attached_to,
        Some(root.object_ref(host))
    );
}

#[test]
fn protection_from_the_aura_prevents_the_move_without_preventing_token_creation() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER), (TOKEN, &PROTECTED)]);
    let mut g = scenario(P);
    spawn(&mut g, P, Card::HillGiant, Battlefield);
    let (aura, host) = enter_aura(&mut g);
    settle(&mut g);
    let created = tokens(&g);
    assert_eq!(created.len(), 1);
    assert!(
        g.keywords(created[0].card)
            .contains(Keywords::PROTECTION_WHITE)
    );
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
}

#[test]
fn remembered_recipient_menus_and_validation_scale_with_the_token_batch() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER)]);
    for width in [4, 40, 171] {
        let mut g = scenario(P);
        let source = spawn(&mut g, P, Card::HillGiant, Battlefield);
        g.add_counter(source, CounterKind::PlusOne, width - 1);
        let (aura, host) = enter_aura(&mut g);
        passes(&mut g);
        let created = tokens(&g);
        assert_eq!(created.len(), width as usize);
        let object = *created.last().unwrap();
        for attacking in [false, true] {
            if attacking {
                for token in &created {
                    g.state.attackers.push(Attacker {
                        card: token.card,
                        defender: Some(CombatDefender::Player(Q)),
                        blocked: false,
                    });
                }
            }
            let limit = 2048 + 360 * g.state.objects.len();
            Game::limit_next_legality_check(limit);
            let menu = g.legal_action_space();
            assert!(!menu.manual_actions);
            assert_eq!(
                menu.choices
                    .iter()
                    .filter(|a| matches!(a, Action::ChooseEffectObject { .. }))
                    .count(),
                created.len()
            );
            let old = g.object_ref(host);
            Game::limit_next_legality_check(limit);
            reject(&mut g, Action::ChooseEffectObject { object: old });
            let mut child = g.clone();
            Game::limit_next_legality_check(limit);
            act(&mut child, Action::ChooseEffectObject { object });
            assert_eq!(child.object_view(aura).attached_to, Some(object));
        }
    }
}
