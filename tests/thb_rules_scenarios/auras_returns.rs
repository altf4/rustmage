//! Exact graveyard returns, non-targeted attachment choices and new Aura forms.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const PROTECT: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cycling: false,
    once_per_turn: false,
    sorcery: false,
    exhaust: false,
    cost: ActivationCost {
        colored: [1, 0, 0, 0, 1, 0],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GrantKeywords {
        subject: Subject::Source,
        keywords: Keywords::INDESTRUCTIBLE,
    }],
};
const RETURN_AS_AURA: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceAsCreatureAura { activation: 1 }],
    }],
    activated: &[
        PROTECT,
        ActivatedAbility {
            program: &[Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
            ..PROTECT
        },
    ],
    extras: &CardExtras {
        self_granted_activation_templates: &[1],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(32)),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::PROTECTION_EVERYTHING,
    ..CardRules::EMPTY
};
const HIDDEN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::HEXPROOF,
    ..CardRules::EMPTY
};
fn murder(g: &mut Game, p: Player, id: CardId) {
    let kill = put(g, p, "Murder", Zone::Hand);
    cast(g, kill, Some(Target::Card(id)));
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
}

#[test]
fn a_stolen_creature_returns_blank_with_a_new_activation_on_the_aura_itself() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &RETURN_AS_AURA),
        (Card::GoblinPiker, &PROTECTED),
        (Card::HillGiant, &HIDDEN),
        (Card::Divination, &COPY),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let protected = spawn(&mut g, p, Card::GoblinPiker, Zone::Battlefield);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let id = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    g.change_controller(g.object_ref(id), p);
    let printed = Action::AnnounceActivate {
        card: id,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(g.legal_actions().contains(&printed));
    murder(&mut g, p, id);
    let mut stale = g.clone();
    stale.move_object(id, Zone::Hand);
    stale.move_object(id, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(id).zone, Zone::Graveyard);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let attach = |g: &Game, card| Action::ChooseAuraAttachment {
        object: g.object_ref(card),
    };
    for target in [protected, other] {
        let action = attach(&g, target);
        reject(&mut g, action);
    }
    let action = attach(&g, host);
    branch(&mut g, action);
    settle(&mut g);
    let aura = g.object_view(id);
    assert_eq!(
        (aura.owner, aura.controller, aura.kinds, aura.attached_to),
        (p.other(), p, 32, Some(g.object_ref(host)))
    );
    assert!(aura.has_subtype("Aura") && !aura.has_subtype("Bear"));
    assert!(!aura.keywords.contains(Keywords::TRAMPLE));
    reject(&mut g, printed.clone());
    reject(
        &mut g,
        Action::AnnounceReturnedAuraAbility {
            grantor: aura.reference,
        },
    );
    let acquired = g.legal_actions().into_iter().find(|action| {
        matches!(action, Action::AnnounceSelfGrantedAbility { source, .. } if *source == aura.reference)
    }).unwrap();
    let mut copy = g.clone();
    let spell = spawn(&mut copy, p, Card::Divination, Zone::Hand);
    cast(&mut copy, spell, Some(Target::Card(id)));
    settle(&mut copy);
    let token = copy
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.zone == Zone::Battlefield && o.is_token())
        .unwrap();
    assert!(token.kinds & 1 != 0 && token.has_subtype("Bear") && !token.has_subtype("Aura"));
    assert!(token.keywords.contains(Keywords::TRAMPLE));
    let mut blink = g.clone();
    blink.move_object(id, Zone::Exile);
    blink.move_object(id, Zone::Battlefield);
    assert!(blink.object_view(id).has_subtype("Bear"));
    assert!(blink.keywords(id).contains(Keywords::TRAMPLE));
    reject(&mut blink, acquired.clone());
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut g, acquired.clone());
    g.state.players[p.index()].mana[4] = 1;
    branch(&mut g, acquired);
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(
        g.state.stack.last().unwrap().source.unwrap().object,
        aura.reference
    );
    g.move_object(id, Zone::Hand);
    settle(&mut g);
    assert!(g.keywords(host).contains(Keywords::INDESTRUCTIBLE));
    assert!(!g.keywords(other).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn no_legal_creature_means_no_return_and_losing_the_enchant_ability_ends_the_aura() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &RETURN_AS_AURA),
        (Card::GoblinPiker, &PROTECTED),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let id = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    spawn(&mut g, p, Card::GoblinPiker, Zone::Battlefield);
    let mut legal = g.clone();
    murder(&mut g, p, id);
    settle(&mut g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    let bearer = put(&mut legal, p, "Bear Cub", Zone::Battlefield);
    murder(&mut legal, p, id);
    act(&mut legal, Action::Pass);
    act(&mut legal, Action::Pass);
    let object = legal.object_ref(bearer);
    branch(&mut legal, Action::ChooseAuraAttachment { object });
    settle(&mut legal);
    let source = legal.object_ref(id);
    legal.remove_abilities_exact(&[source], source, p, AnimationDuration::Permanent);
    legal.state_based_actions();
    settle(&mut legal);
    assert_eq!(legal.object_view(id).zone, Zone::Graveyard);
    assert!(legal.object_view(id).has_subtype("Bear"));
}

const TEMPORARY_AURAS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnGraveyardAurasToControlledCreatures {
                end_step_ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDelayedBattlefieldObjects],
        },
    ],
    ..CardRules::EMPTY
};

fn order_timestamps(g: &mut Game) {
    while matches!(g.state.pending, Pending::EntryTimestamp { .. }) {
        choose(g, |a| matches!(a, Action::ChooseEntryTimestamp { .. }));
    }
}
#[test]
fn temporary_aura_batch_rejects_invalid_hosts_and_marks_only_actual_entrants() {
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TEMPORARY_AURAS),
        (Card::GoblinPiker, &PROTECTED),
        (Card::HillGiant, &HIDDEN),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let protected = spawn(&mut g, p, Card::GoblinPiker, Zone::Battlefield);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let wrong = put(&mut g, p, "Glittering Frost", Zone::Graveyard);
    let player_aura = put(&mut g, p, "Grievous Wound", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Pacifism", Zone::Graveyard);
    let [a, b, c] = [0, 1, 2].map(|_| put(&mut g, p, "Pacifism", Zone::Graveyard));
    let effect = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
    cast(&mut g, effect, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    g.move_object(effect, Zone::Graveyard);
    let mut none = g.clone();
    settle(&mut none);
    assert_eq!(none.object_view(a).zone, Zone::Graveyard);
    let host = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let pick = |g: &Game, id| Action::SelectGraveyardReturn {
        object: g.object_ref(id),
    };
    for id in [foreign, wrong, player_aura, effect] {
        let action = pick(&g, id);
        reject(&mut g, action);
    }
    let mut declined = g.clone();
    branch(&mut declined, Action::FinishGraveyardReturn);
    settle(&mut declined);
    assert_eq!(declined.object_view(a).zone, Zone::Graveyard);
    for id in [a, b] {
        let action = pick(&g, id);
        branch(&mut g, action.clone());
        reject(&mut g, action);
    }
    branch(&mut g, Action::FinishGraveyardReturn);
    for _ in 0..2 {
        order_timestamps(&mut g);
        assert_eq!(g.object_view(a).zone, Zone::Graveyard);
        assert_eq!(g.object_view(b).zone, Zone::Graveyard);
        for id in [other, protected, land] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseAuraAttachment { object });
        }
        let object = g.object_ref(host);
        branch(&mut g, Action::ChooseAuraAttachment { object });
    }
    order_timestamps(&mut g);
    settle(&mut g);
    for id in [a, b] {
        assert_eq!(g.object_view(id).attached_to, Some(g.object_ref(host)));
        assert!(g.object_view(id).exile_on_exit);
    }
    assert_eq!(g.object_view(c).zone, Zone::Graveyard);
    assert!(!g.object_view(c).exile_on_exit);
    let mut death = g.clone();
    death.move_object(host, Zone::Graveyard);
    death.state_based_actions();
    settle(&mut death);
    for id in [a, b] {
        assert_eq!(death.object_view(id).zone, Zone::Exile);
    }
    g.move_object(a, Zone::Hand);
    assert_eq!(g.object_view(a).zone, Zone::Exile);
    g.move_object(a, Zone::Hand);
    cast(&mut g, a, Some(Target::Card(other)));
    settle(&mut g);
    assert!(!g.object_view(a).exile_on_exit);
    g.state.active = p.other();
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    g.state.active = p;
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    branch(&mut g, Action::Pass);
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Battlefield);
    assert_eq!(g.object_view(b).zone, Zone::Exile);
    assert_eq!(g.object_view(c).zone, Zone::Graveyard);
}

#[test]
fn simultaneous_enchantment_return_cannot_enchant_another_entrant() {
    const RETURN_ALL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::ReturnOwnedGraveyardPermanentsOfKinds(32)],
        ),
        ..CardRules::EMPTY
    };
    let _scope =
        fixture_rules::activate(&[(Card::Divination, &RETURN_ALL), (Card::HillGiant, &HIDDEN)]);
    let p = Player::P1;
    for with_host in [false, true] {
        let mut g = scenario(p);
        let host = with_host.then(|| spawn(&mut g, p.other(), Card::HillGiant, Zone::Battlefield));
        let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
        let creature = put(&mut g, p, "Bamboo Grove Archer", Zone::Graveyard);
        let opposing = put(&mut g, p.other(), "Bamboo Grove Archer", Zone::Graveyard);
        let nonenchantment = put(&mut g, p, "Bear Cub", Zone::Graveyard);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        order_timestamps(&mut g);
        if let Some(host) = host {
            assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
            let object = g.object_ref(creature);
            reject(&mut g, Action::ChooseAuraAttachment { object });
            let object = g.object_ref(host);
            branch(&mut g, Action::ChooseAuraAttachment { object });
        }
        order_timestamps(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
        assert_eq!(
            g.object_view(aura).attached_to,
            host.map(|id| g.object_ref(id))
        );
        assert_eq!(
            g.object_view(aura).zone,
            if with_host {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(g.object_view(opposing).zone, Zone::Graveyard);
        assert_eq!(g.object_view(nonenchantment).zone, Zone::Graveyard);
    }
}

#[test]
fn sequential_return_modes_can_enchant_the_earlier_creature_or_retain_one_legal_group() {
    const OWN: TargetRule = TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 1,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    };
    const AURA: TargetSpec = TargetSpec::one(TargetRule::Filtered {
        base: &TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 32,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        predicate: &TargetPredicate::Subtype("Aura"),
    });
    const RETURN: Instruction = Instruction::ReturnTargets(ReturnSpec::OWNER);
    const MODES: CardRules = CardRules {
        effect: Effect::Modal(&[
            SpellMode {
                text: "Creature",
                targets: one(OWN),
                program: &[RETURN],
            },
            SpellMode {
                text: "Aura",
                targets: TargetPlan::Single(AURA),
                program: &[RETURN],
            },
            SpellMode {
                text: "Both",
                targets: TargetPlan::Groups(&[TargetSpec::one(OWN), AURA]),
                program: &[RETURN, Instruction::SelectGroup(1), RETURN],
            },
        ]),
        mode_counts: Some(&[1, 1, 2]),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Divination, &MODES)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
    let creature = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    branch(&mut g, Action::AnnounceCast { card: spell });
    branch(&mut g, Action::ChooseMode { mode: 2 });
    for target in [creature, aura] {
        branch(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    pay(&mut g);
    for gone in [Some(creature), Some(aura), None] {
        let mut child = g.clone();
        if let Some(id) = gone {
            child.move_object(id, Zone::Hand);
            child.move_object(id, Zone::Graveyard);
        }
        act(&mut child, Action::Pass);
        branch(&mut child, Action::Pass);
        let host = if gone == Some(creature) {
            other
        } else {
            creature
        };
        assert_eq!(child.object_view(host).zone, Zone::Battlefield);
        if gone != Some(aura) {
            let object = child.object_ref(host);
            branch(&mut child, Action::ChooseAuraAttachment { object });
            assert_eq!(child.object_view(aura).attached_to, Some(object));
        }
        settle(&mut child);
        if let Some(id) = gone {
            assert_eq!(child.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn returning_as_a_blank_aura_suppresses_the_physical_cards_entry_copy() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &RETURN_AS_AURA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let mimic = put(&mut g, p, "Glasspool Mimic // Glasspool Shore", Zone::Hand);
    cast(&mut g, mimic, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let object = g.object_ref(host);
    branch(
        &mut g,
        Action::ChooseEntryCopy {
            object: Some(object),
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(mimic).name, g.object_view(host).name);
    murder(&mut g, p, mimic);
    let physical = g.object_view(mimic);
    assert_ne!(physical.colors, g.object_view(host).colors);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let attach = Action::ChooseAuraAttachment { object };
    assert_eq!(g.legal_actions(), vec![Action::Concede, attach.clone()]);
    branch(&mut g, attach);
    settle(&mut g);
    let aura = g.object_view(mimic);
    assert_eq!((aura.name, aura.colors), (physical.name, physical.colors));
    assert_eq!((aura.kinds, aura.attached_to), (32, Some(object)));
    assert!(aura.has_subtype("Aura"));
    assert!(!aura.keywords.contains(Keywords::TRAMPLE));
    assert!(g.legal_actions().iter().any(|action| {
        matches!(action, Action::AnnounceSelfGrantedAbility { source, .. } if *source == aura.reference)
    }));
}

#[test]
fn returning_as_a_blank_aura_skips_printed_entry_choices_tapping_and_counters() {
    const MODIFIED: CardRules = CardRules {
        entry: EntryTapped::Always,
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::CreatureType),
            fixed_entry_counters: &[(CounterKind::Charge, 2)],
            self_granted_activation_templates: &[1],
            ..CardExtras::EMPTY
        },
        ..RETURN_AS_AURA
    };
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &MODIFIED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let body = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    murder(&mut g, p, body);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let object = g.object_ref(host);
    branch(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(body).attached_to, Some(object));
    assert!(!g.object_view(body).tapped);
    assert_eq!(g.counter_count(body, CounterKind::Charge), 0);
}

#[test]
fn temporary_auras_check_protection_with_their_battlefield_colors() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &TEMPORARY_AURAS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let leyline = put(&mut g, p, "Leyline of the Guildpact", Zone::Battlefield);
    let protected = put(&mut g, p, "Spectrum Sentinel", Zone::Battlefield);
    let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
    cast(&mut g, source, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    g.move_object(source, Zone::Graveyard);
    let select = Action::SelectGraveyardReturn {
        object: g.object_ref(aura),
    };
    let attach = Action::ChooseAuraAttachment {
        object: g.object_ref(protected),
    };
    let mut only = g.clone();
    act(&mut only, Action::Pass);
    act(&mut only, Action::Pass);
    reject(&mut only, select.clone());
    settle(&mut only);
    assert_eq!(only.object_view(aura).zone, Zone::Graveyard);

    let mut allowed = g.clone();
    allowed.move_object(leyline, Zone::Exile);
    act(&mut allowed, Action::Pass);
    act(&mut allowed, Action::Pass);
    branch(&mut allowed, select.clone());
    if allowed
        .legal_actions()
        .contains(&Action::FinishGraveyardReturn)
    {
        act(&mut allowed, Action::FinishGraveyardReturn);
    }
    branch(&mut allowed, attach.clone());
    settle(&mut allowed);
    assert_eq!(
        allowed.object_view(aura).attached_to,
        Some(allowed.object_ref(protected))
    );

    let legal = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    branch(&mut g, select);
    if g.legal_actions().contains(&Action::FinishGraveyardReturn) {
        act(&mut g, Action::FinishGraveyardReturn);
    }
    reject(&mut g, attach);
    let object = g.object_ref(legal);
    branch(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
}

#[test]
fn crowded_aura_return_preserves_candidate_order_and_rejects_protected_hosts() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &TEMPORARY_AURAS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Leyline of the Guildpact", Zone::Battlefield);
    let mut hosts = Vec::new();
    let mut protected = Vec::new();
    for _ in 0..64 {
        let id = put(&mut g, p, "Spectrum Sentinel", Zone::Battlefield);
        protected.push(g.object_ref(id));
        let id = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        hosts.push(g.object_ref(id));
    }
    let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
    cast(&mut g, source, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    g.move_object(source, Zone::Graveyard);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let object = g.object_ref(aura);
    act(&mut g, Action::SelectGraveyardReturn { object });
    if g.legal_actions().contains(&Action::FinishGraveyardReturn) {
        act(&mut g, Action::FinishGraveyardReturn);
    }

    let started = std::time::Instant::now();
    let legal = g.legal_actions();
    eprintln!(
        "Aura attachment enumeration with 128 creatures took {:?}",
        started.elapsed()
    );
    let actual: Vec<_> = legal
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseAuraAttachment { object } => Some(object),
            _ => None,
        })
        .collect();
    assert_eq!(actual, hosts);
    assert_eq!(g.observe(p).aura_entry.unwrap().candidates, hosts);
    reject(
        &mut g,
        Action::ChooseAuraAttachment {
            object: protected[63],
        },
    );
    let object = hosts[63];
    branch(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
}
