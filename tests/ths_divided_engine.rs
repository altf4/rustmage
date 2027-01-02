//! Divided triggered damage and simultaneous current-power damage to its exact source.
use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const MONSTER: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::GREEN),
        &[
            Instruction::ActivationXWithMinimum {
                symbols: 2,
                minimum: 0,
            },
            Instruction::Monstrosity(AmountValue::ChosenX),
        ],
    )],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesMonstrous,
        targets: TargetPlan::up_to(usize::MAX, TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::DamageDivided {
                total: AmountValue::ChosenX,
                remember_creatures: false,
            },
            Instruction::PowerDamage {
                sources: &[0],
                recipients: CreaturePowerDamageRecipients::AbilitySource,
                factor: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    branch(g, Action::Pass);
}
fn activate(g: &mut Game, card: CardId, value: u32) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    branch(g, Action::ChooseX { value });
    pay(g);
}
fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn split(g: &mut Game, shares: &[(CardId, u64)]) {
    for &(id, _) in shares {
        branch(g, target(id));
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        branch(g, Action::FinishTargets);
    }
    for &(id, amount) in shares {
        if let Some(choice) = g.target_amount_choice() {
            assert_eq!(choice.target.target, Target::Card(id));
            reject(g, Action::AllocateTargetAmount { amount: 0 });
            reject(
                g,
                Action::AllocateTargetAmount {
                    amount: choice.maximum + 1,
                },
            );
            branch(g, Action::AllocateTargetAmount { amount });
        }
    }
    let packet = g.state.stack.last().unwrap();
    let allocations = packet.target_allocations.as_ref().unwrap();
    assert_eq!(allocations.len(), shares.len());
    for (row, &(id, amount)) in allocations.iter().zip(shares) {
        assert_eq!(row.target.object, Some(g.object_ref(id)));
        assert_eq!(row.amount, amount);
    }
}

#[test]
fn the_first_resolving_activation_sets_division_regardless_of_counter_replacements() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MONSTER)]);
    for (replacement, counters) in [
        (None, 3),
        (Some("Doubling Season"), 6),
        (Some("Solemnity"), 0),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        let [lost, live] = [(); 2].map(|_| put(&mut g, Q, "Hill Giant", Zone::Battlefield));
        if let Some(name) = replacement {
            put(&mut g, P, name, Zone::Battlefield);
        }
        activate(&mut g, card, 1);
        activate(&mut g, card, 3);
        passes(&mut g);
        assert!(g.object_view(card).monstrous);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), counters);
        assert_eq!(g.state.pending, Pending::Targets { player: P });
        reject(&mut g, target(card));
        reject(&mut g, Action::ChooseX { value: 1 });
        let mut repeated = g.clone();
        act(&mut repeated, target(live));
        reject(&mut repeated, target(live));
        split(&mut g, &[(live, 2), (lost, 1)]);
        let trigger = g.state.stack.last().unwrap();
        assert_eq!(trigger.x, Some(3));
        assert_eq!(trigger.announced_division.as_deref(), Some(&3));
        let mut none = g.clone();
        none.change_controller(none.object_ref(live), P);
        none.move_object(lost, Zone::Exile);
        settle(&mut none);
        assert_eq!(none.object_view(card).damage, 0);
        assert_eq!(none.object_view(live).damage, 0);
        g.move_object(lost, Zone::Exile);
        g.move_object(lost, Zone::Battlefield);
        settle(&mut g);
        assert_eq!(g.object_view(live).damage, 2);
        assert_eq!(g.object_view(lost).damage, 0);
        assert_eq!(g.object_view(card).damage, 3);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), counters);
    }
}

#[test]
fn trigger_allows_an_empty_division_but_never_more_targets_than_x() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MONSTER)]);
    for (x, creatures) in [(0, 2), (1, 2), (2, 0), (2, 3)] {
        let mut g = scenario(Q);
        let card = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let opponents: Vec<_> = (0..creatures)
            .map(|_| put(&mut g, P, "Hill Giant", Zone::Battlefield))
            .collect();
        g.state.players[Q.index()].mana = [0, 0, 0, 0, 1, 2 * x];
        act(
            &mut g,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(&mut g, Action::ChooseX { value: x + 1 });
        branch(&mut g, Action::ChooseX { value: x });
        reject(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, 2 * x],
            },
        );
        pay(&mut g);
        assert_eq!(g.state.players[Q.index()].mana, [0; 6]);
        passes(&mut g);
        if x != 0 && creatures != 0 {
            let mut full = g.clone();
            for &id in &opponents[..x as usize] {
                act(&mut full, target(id));
            }
            reject(&mut full, target(opponents[x as usize]));
            branch(&mut g, Action::FinishTargets);
        }
        let trigger = g.state.stack.last().unwrap();
        assert_eq!(trigger.x, Some(x));
        assert!(trigger.targets.is_empty());
        settle(&mut g);
        assert!(g.object_view(card).monstrous);
        assert_eq!(g.object_view(card).damage, 0);
        for id in opponents {
            assert_eq!(g.object_view(id).damage, 0);
        }
    }
}

#[test]
fn lethal_and_prevented_first_hits_still_get_one_simultaneous_answer() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MONSTER)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let doomed = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let shielded = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.add_counter(shielded, CounterKind::Shield, 1);
    activate(&mut g, card, 3);
    passes(&mut g);
    split(&mut g, &[(doomed, 2), (shielded, 1)]);
    let mut shared = g.clone();
    shared.add_counter(card, CounterKind::Shield, 1);
    settle(&mut shared);
    assert_eq!(shared.counter_count(card, CounterKind::Shield), 0);
    assert_eq!(shared.object_view(card).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(doomed).zone, Zone::Graveyard);
    assert_eq!(g.object_view(shielded).damage, 0);
    assert_eq!(g.counter_count(shielded, CounterKind::Shield), 0);
    assert_eq!(g.object_view(card).damage, 5);
}

#[test]
fn wither_replacements_complete_before_the_return_event_samples_power() {
    const BODY: CardRules = CardRules {
        effect: Effect::Creature(5, 8),
        ..CardRules::EMPTY
    };
    let _fixture =
        fixture_rules::activate(&[(Card::GrizzlyBears, &MONSTER), (Card::HillGiant, &BODY)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut g, Q, "Doubling Season", Zone::Battlefield);
    }
    activate(&mut g, card, 1);
    passes(&mut g);
    split(&mut g, &[(foe, 1)]);
    g.grant_keyword_effects(
        &[card],
        g.object_ref(card),
        Keywords::WITHER.union(Keywords::LIFELINK),
    );
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.object_view(card).damage, 0);
    let replace = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ChooseReplacement { .. }))
        .unwrap();
    branch(&mut g, replace);
    settle(&mut g);
    assert_eq!(g.counter_count(foe, CounterKind::MinusOne), 4);
    assert_eq!(g.object_view(foe).damage, 0);
    assert_eq!(g.state.players[P.index()].life, 21);
    assert_eq!(g.object_view(card).damage, 1);
}

#[test]
fn a_departed_dealer_uses_its_last_characteristics_and_a_returned_card_is_not_hit() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MONSTER)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    activate(&mut g, card, 2);
    passes(&mut g);
    split(&mut g, &[(foe, 2)]);
    let old = g.object_ref(card);
    g.grant_keyword_effects(&[card], old, Keywords::LIFELINK);
    g.move_object(card, Zone::Exile);
    g.move_object(card, Zone::Battlefield);
    assert_ne!(g.object_ref(card), old);
    settle(&mut g);
    assert_eq!(g.object_view(foe).damage, 2);
    assert_eq!(g.state.players[P.index()].life, 22);
    assert_eq!(g.object_view(card).damage, 0);
    assert!(!g.object_view(card).monstrous);
}

#[test]
fn retargeting_a_copy_keeps_the_original_division_slots_and_x() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_ABILITY)),
            &[Instruction::CopyTargetAbility {
                group: 0,
                amount: AmountValue::Fixed(1),
            }],
        ),
        ..CardRules::EMPTY
    };
    const BODY: CardRules = CardRules {
        effect: Effect::Creature(1, 8),
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MONSTER),
        (Card::HillGiant, &BODY),
        (Card::Shock, &COPY),
    ]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let [a, b, c] = [(); 3].map(|_| put(&mut g, Q, "Hill Giant", Zone::Battlefield));
    activate(&mut g, card, 3);
    passes(&mut g);
    // Committed targets sort by identity, but allocations stay in declaration order.
    split(&mut g, &[(b, 2), (a, 1)]);
    let original = g.state.stack.last().unwrap().id;
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Stack(original)));
    passes(&mut g);
    let choice = g.observe(P).retarget.unwrap();
    assert_eq!(choice.item.x, Some(3));
    let index = choice
        .original
        .iter()
        .position(|r| r.target == Target::Card(b))
        .unwrap();
    branch(
        &mut g,
        Action::SetStackTarget {
            index: index.try_into().unwrap(),
            target: Target::Card(c),
        },
    );
    branch(&mut g, Action::FinishStackTargets);
    assert!(g.state.stack.last().unwrap().is_copy);
    passes(&mut g);
    assert_eq!(
        [a, b, c, card].map(|id| g.object_view(id).damage),
        [1, 0, 2, 2]
    );
    assert_eq!(g.state.stack.last().unwrap().id, original);
    settle(&mut g);
    assert_eq!(
        [a, b, c, card].map(|id| g.object_view(id).damage),
        [2, 2, 2, 4]
    );
}

#[test]
fn power_damage_to_the_ability_source_indexes_stat_providers_once() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MONSTER)]);
    for (dealers, providers) in [(1, 40), (40, 40), (40, 171), (171, 171)] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        activate(&mut g, card, 0);
        passes(&mut g);
        let mut item = g.state.stack.last().unwrap().clone();
        // Isolate the second instruction and sample before state-based actions.
        let rats: Vec<_> = (0..providers)
            .map(|_| put(&mut g, Q, "Rat Colony", Zone::Battlefield))
            .collect();
        item.targets = rats[..dealers]
            .iter()
            .map(|&id| g.bind_target(Target::Card(id)))
            .collect();
        Game::take_layered_stat_work();
        g.creature_power_damage(&item, &[0], CreaturePowerDamageRecipients::AbilitySource, 1);
        let (visits, _) = Game::take_layered_stat_work();
        assert_eq!(
            g.object_view(card).damage,
            (dealers * (providers + 1)) as i128
        );
        assert!(
            visits <= 8 * (dealers + providers),
            "{visits} stat providers visited for {dealers} dealers among {providers} Rats"
        );
    }
}

#[test]
fn power_damage_does_not_inspect_unrelated_trigger_multipliers_per_dealer() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MONSTER)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    activate(&mut g, card, 0);
    passes(&mut g);
    let mut item = g.state.stack.last().unwrap().clone();
    // Each dealer also multiplies entry triggers. Sampling a damage source
    // must not materialize a full public view with that trigger inventory.
    let dealers: Vec<_> = (0..256)
        .map(|_| put(&mut g, Q, "Yarok, the Desecrated", Zone::Battlefield))
        .collect();
    item.targets = dealers
        .iter()
        .map(|&id| g.bind_target(Target::Card(id)))
        .collect();
    g.add_counter(dealers[0], CounterKind::PlusOne, 2);
    g.state.attackers.push(Attacker {
        card: dealers[0],
        defender: Some(CombatDefender::Player(P)),
        blocked: false,
    });
    Game::limit_next_legality_check(300 * g.state.objects.len());
    let hits = g
        .check_work(|| {
            ability_evaluation::during_visit(&g, || {
                g.creature_power_damage_events(
                    &item,
                    &[0],
                    CreaturePowerDamageRecipients::AbilitySource,
                    1,
                )
            })
        })
        .expect("sampling dealers must not scan trigger multipliers per creature");
    assert_eq!(hits.len(), dealers.len());
    assert_eq!(hits[0].amount, 5);
    assert!(hits[0].source.facts.attacking);
    assert!(hits[0].source.facts.modified);
    for (&id, hit) in dealers.iter().zip(hits) {
        assert_eq!(hit.source, g.damage_source(id));
        assert_eq!(hit.target, Target::Card(card));
    }
}

#[test]
fn sampled_dealers_preserve_exact_attachment_and_keyword_characteristics() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MONSTER)]);
    let mut g = scenario(P);
    let card = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    activate(&mut g, card, 0);
    passes(&mut g);
    let mut item = g.state.stack.last().unwrap().clone();
    let equipped = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, Q, "Yarok, the Desecrated", Zone::Battlefield);
    let sword = put(&mut g, Q, "Short Sword", Zone::Battlefield);
    g.state.objects[sword as usize].attached_to = Some(g.object_ref(equipped));
    item.targets = [equipped, other]
        .map(|id| g.bind_target(Target::Card(id)))
        .to_vec();
    for _ in 0..2 {
        let hits = ability_evaluation::during_visit(&g, || {
            g.creature_power_damage_events(
                &item,
                &[0],
                CreaturePowerDamageRecipients::AbilitySource,
                1,
            )
        });
        assert_eq!(hits.len(), 2);
        for (id, hit) in [equipped, other].into_iter().zip(hits) {
            let view = g.object_view(id);
            assert_eq!(hit.source, event_objects::actor(&view));
            assert_eq!(hit.amount, view.power);
            assert_eq!(
                hit.source.facts.modified,
                g.state.objects[sword as usize].attached_to == Some(g.object_ref(id))
            );
        }
        g.state.objects[sword as usize].attached_to = Some(g.object_ref(other));
    }
}
