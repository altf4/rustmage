//! Copiable trigger instances and the last permanent enchanted by a cost source.
use crate::{
    activation,
    flows::{advance, attack, start_step},
    forks::branch,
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

fn pay_with(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    branch(game, Action::ChooseAdditionalCost { object });
    pay(game);
}

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ATTACHED_CANT_ATTACK_OR_BLOCK,
            StaticAbilityFragment::AttachedActivationsProhibited,
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::return_source(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Green, ChoiceColor::Blue],
        )),
        &[Instruction::put_counters(
            Subject::Attached,
            CounterKind::PlusOne,
            2,
        )],
    )],
    ..CardRules::EMPTY
};

#[test]
fn returning_the_aura_is_a_cost_and_a_new_attachment_cannot_redirect_the_old_ability() {
    let aura_card = Card::from_name("Dark Favor").unwrap();
    let _rules = fixture_rules::activate(&[(aura_card, &AURA)]);
    let mut g = scenario(P);
    let aura = spawn(&mut g, P, aura_card, Hand);
    let host = put(&mut g, P, "Llanowar Elves", Battlefield);
    let other = put(&mut g, P, "Bear Cub", Battlefield);
    cast(&mut g, aura, Some(Target::Card(host)));
    settle(&mut g);
    let former = g.object_ref(host);
    let first = g.object_ref(aura);
    assert_eq!(g.object_view(aura).attached_to, Some(former));
    reject(&mut g, Action::TapMana { card: host });
    let mut combat = g.clone();
    advance(&mut combat, |g| g.state.pending == Pending::Attackers);
    reject(&mut combat, Action::Attack { card: host });
    let mut defence = g.clone();
    defence.state.active = Q;
    defence.state.priority = Q;
    let attacker = put(&mut defence, Q, "Bear Cub", Battlefield);
    attack(&mut defence, attacker);
    advance(&mut defence, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut defence,
        Action::Block {
            attacker,
            blocker: host,
        },
    );
    let mut short = g.clone();
    short.state.players[P.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut short, activation(aura, 0));
    g.state.players[P.index()].mana = [0, 1, 0, 0, 1, 1];
    branch(&mut g, activation(aura, 0));
    reject(&mut g, Action::ChooseAdditionalCost { object: former });
    pay_with(&mut g, aura);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.object_view(aura).zone, Hand);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].targets.is_empty());
    assert_eq!(g.state.stack[0].source_attachment, Some(former));
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 0);
    branch(&mut g, Action::TapMana { card: host });
    let mut blink = g.clone();
    blink.move_object(host, Exile);
    blink.move_object(host, Battlefield);
    settle(&mut blink);
    assert_ne!(blink.object_ref(host), former);
    assert_eq!(blink.counter_count(host, CounterKind::PlusOne), 0);
    // Flash on the fixture allows a recast before the activation resolves.
    g.state.players[P.index()].mana = [8; 6];
    cast(&mut g, aura, Some(Target::Card(other)));
    passes(&mut g);
    assert_ne!(g.object_ref(aura), first);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(other)));
    settle(&mut g);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 2);
    assert_eq!(g.counter_count(other, CounterKind::PlusOne), 0);
}

#[test]
fn a_stolen_aura_returns_to_its_owner_and_uses_the_untargeted_host() {
    let aura_card = Card::from_name("Dark Favor").unwrap();
    let _rules = fixture_rules::activate(&[(aura_card, &AURA)]);
    let mut g = scenario(Q);
    let aura = spawn(&mut g, Q, aura_card, Hand);
    let host = put(&mut g, Q, "Gladecover Scout", Battlefield);
    cast(&mut g, aura, Some(Target::Card(host)));
    settle(&mut g);
    g.record_control(g.object_ref(aura), P, None);
    assert_eq!(g.object_view(aura).controller, P);
    reject(&mut g, activation(aura, 0));
    act(&mut g, Action::Pass);
    branch(&mut g, activation(aura, 0));
    pay_with(&mut g, aura);
    let returned = g.object_view(aura);
    assert_eq!(
        (returned.zone, returned.owner, returned.controller),
        (Hand, Q, Q)
    );
    assert_eq!(g.state.stack[0].controller, P);
    assert!(g.state.stack[0].targets.is_empty());
    settle(&mut g);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 2);
}

const MIMIC: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter::CREATURE],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldWithTrigger { ability: 0 },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::COPY_EACH_UPKEEP_IF_NONTOKEN],
    ..CardRules::EMPTY
};

fn copy_action(g: &Game, donor: CardId) -> Action {
    Action::ChooseEntryCopy {
        object: Some(g.object_ref(donor)),
    }
}

fn enter(g: &mut Game, name: &str, donor: CardId) -> CardId {
    let card = put(g, P, name, Hand);
    cast(g, card, None);
    passes(g);
    let action = copy_action(g, donor);
    branch(g, action);
    card
}

fn copies(g: &Game, id: CardId) -> Vec<CopiedTriggerTemplate> {
    let view = g.object_view(id);
    let triggers = view.copied_triggers.unwrap();
    for template in triggers.templates() {
        assert_eq!(
            (template.definition, template.ability),
            (Card::HillGiant, 0)
        );
        assert_eq!(template.kind, CopiedTriggerKind::Program);
    }
    triggers.templates().to_vec()
}

#[test]
fn a_copy_keeps_its_donors_entry_effects_but_no_state_or_simultaneous_entrants() {
    const DONOR: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        enters: InitialCounters {
            plus_one: 2,
            ..CardRules::EMPTY.enters
        },
        triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &MIMIC), (Card::GrizzlyBears, &DONOR)]);
    let mut g = scenario(P);
    let model = put(&mut g, Q, "Grizzly Bears", Battlefield);
    g.add_counter(model, CounterKind::PlusOne, 5);
    g.state.objects[model as usize].tapped = true;
    g.state.objects[model as usize].gained_keywords = Keywords::HEXPROOF;
    let aura = put(&mut g, Q, "Dark Favor", Battlefield);
    g.reattach_battlefield_aura(g.object_ref(aura), g.object_ref(model));
    let mimic = put(&mut g, P, "Hill Giant", Graveyard);
    let other = put(&mut g, P, "Bear Cub", Graveyard);
    let moves = vec![
        g.entry_move(mimic, Battlefield, false),
        g.entry_move(other, Battlefield, false),
    ];
    g.stage_entries(moves, None);
    assert!(g.advance_entries());
    let offer = g.observe(P).entry_copy.unwrap();
    assert!(offer.optional);
    assert_eq!(offer.candidates, vec![g.object_ref(model)]);
    let bad = copy_action(&g, other);
    reject(&mut g, bad);
    let mut declined = g.clone();
    branch(&mut declined, Action::ChooseEntryCopy { object: None });
    settle(&mut declined);
    assert_eq!(declined.object_view(mimic).zone, Graveyard);
    assert!(declined.on_battlefield(other));
    let take = copy_action(&g, model);
    branch(&mut g, take);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 23);
    assert_eq!(g.counter_count(mimic, CounterKind::PlusOne), 2);
    assert_eq!(stats(&g, mimic), (3, 3));
    assert!(!g.object_view(mimic).tapped);
    assert!(!g.keywords(mimic).contains(Keywords::HEXPROOF));
    assert!(!g.is_enchanted(mimic));
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(model)));
    assert_eq!(copies(&g, mimic).len(), 1);
}

#[test]
fn copied_x_defaults_to_zero_and_does_not_transfer_counters() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MIMIC)]);
    let mut g = scenario(P);
    let ballista = put(&mut g, Q, "Walking Ballista", Battlefield);
    g.add_counter(ballista, CounterKind::PlusOne, 3);
    let mimic = enter(&mut g, "Hill Giant", ballista);
    settle(&mut g);
    assert_eq!(g.counter_count(ballista, CounterKind::PlusOne), 3);
    assert_eq!(g.object_view(mimic).zone, Graveyard);
    assert_eq!(g.object_view(mimic).card, Card::HillGiant);
}

#[test]
fn a_departed_source_copies_its_last_blueprint_and_its_tokens_pass_on_the_trigger() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MIMIC)]);
    let mut g = scenario(P);
    let model = put(&mut g, Q, "Bear Cub", Battlefield);
    let mimic = enter(&mut g, "Hill Giant", model);
    let exact = g.object_ref(mimic);
    assert_eq!(g.object_view(mimic).card, g.object_view(model).card);
    assert!(!g.object_has_rules_abilities(model));
    assert!(g.object_has_rules_abilities(mimic));
    let inherited = copies(&g, mimic);
    assert_eq!(inherited.len(), 1);
    let mut blank = g.clone();
    blank.remove_abilities_exact(&[exact], exact, P, AnimationDuration::EndOfTurn);
    start_step(&mut blank, Step::Upkeep);
    assert!(blank.state.stack.is_empty());
    assert!(!blank.object_has_rules_abilities(mimic));
    let mut theirs = g.clone();
    theirs.state.active = Q;
    start_step(&mut theirs, Step::Upkeep);
    assert!(theirs.state.stack.is_empty());
    start_step(&mut g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].source.unwrap().object, exact);
    assert_eq!(
        g.state.stack[0].acquired_trigger_definition,
        Some(Card::HillGiant)
    );
    g.move_object(mimic, Hand);
    settle(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    let token = tokens[0];
    assert_eq!(g.object_view(token).card, g.object_view(model).card);
    assert_eq!(copies(&g, token), inherited);
    assert!(g.object_has_rules_abilities(token));
    g.state.turn += 2;
    start_step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
    start_step(&mut g, Step::Main1);
    g.state.players[P.index()].mana = [8; 6];
    let clone = enter(&mut g, "Clone", token);
    assert!(!g.object_view(clone).is_token());
    assert_eq!(copies(&g, clone), inherited);
    g.state.turn += 2;
    start_step(&mut g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].source.unwrap().id, clone);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 2);
}

#[test]
fn copying_a_native_token_does_not_make_the_entering_card_a_token() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MIMIC)]);
    let mut g = scenario(P);
    let spirit = Card::from_name("@token/spirit_1_1_white_flying").unwrap();
    g.create_tokens(Q, spirit, 1, false);
    assert!(!g.advance_replacements(false));
    assert!(!g.advance_entries());
    let donor = g.controlled_token_ids(Q).next().unwrap();
    let mimic = enter(&mut g, "Hill Giant", donor);
    assert!(!g.object_view(mimic).is_token());
    assert_eq!(stats(&g, mimic), (1, 1));
    assert!(g.keywords(mimic).contains(Keywords::FLYING));
    start_step(&mut g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let token = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.object_view(token).card, spirit);
    assert_eq!(copies(&g, token), copies(&g, mimic));
}

#[test]
fn a_second_copy_adds_a_distinct_trigger_and_each_token_inherits_both() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &MIMIC)]);
    let mut g = scenario(P);
    let model = put(&mut g, P, "Bear Cub", Battlefield);
    let first = enter(&mut g, "Hill Giant", model);
    let second = enter(&mut g, "Hill Giant", first);
    let templates = copies(&g, second);
    assert_eq!(templates.len(), 2);
    assert_ne!(templates[0].cohort, templates[1].cohort);
    g.move_object(first, Graveyard);
    start_step(&mut g, Step::Upkeep);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        let order = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PutTrigger { .. }))
            .unwrap();
        branch(&mut g, order);
    }
    assert_eq!(g.state.stack.len(), 2);
    assert_ne!(
        g.state.stack[0].acquired_link_cohort,
        g.state.stack[1].acquired_link_cohort
    );
    settle(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert_eq!(copies(&g, token), templates);
    }
    g.move_object(second, Graveyard);
    g.state.turn += 2;
    start_step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
}
