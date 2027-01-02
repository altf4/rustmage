//! Exact grants, cast-from-exile copies and independent delayed entry triggers.
use crate::{flows, forks::branch, passes, pay_if_pending, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const EXTORT: CardRules = CardRules {
    effect: Effect::Creature(2, 7),
    triggers: &[TriggeredAbility::EXTORT, TriggeredAbility::GRANTED_EXTORT],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureTrigger {
            ability: 1,
            other: true,
            nontoken: false,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn extort_uses_each_printed_and_granted_slot_once_and_keeps_the_recipient_as_source() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXTORT)]);
    let mut g = scenario(P);
    let [a, b] = [(); 2].map(|_| put(&mut g, P, "Grizzly Bears", Zone::Battlefield));
    let other = put(&mut g, P, "Tithe Drinker", Zone::Battlefield);
    put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, P, "Ornithopter", Zone::Hand);
    cast(&mut g, spell, None);
    flows::advance(&mut g, |g| g.state.pending == Pending::Priority);
    assert_eq!(g.state.stack.len(), 8);
    let mut sources = g
        .state
        .stack
        .iter()
        .skip(1)
        .map(|packet| {
            assert_eq!(packet.controller, P);
            let source = packet.source.unwrap().object;
            let grantor = packet.attachment_trigger.as_ref().map(|grant| {
                assert!(grant.granted);
                assert_eq!(grant.recipient, source);
                grant.grantor.card
            });
            (source.card, grantor)
        })
        .collect::<Vec<_>>();
    sources.sort_unstable();
    assert_eq!(
        sources,
        [
            (a, None),
            (a, Some(b)),
            (b, None),
            (b, Some(a)),
            (other, None),
            (other, Some(a)),
            (other, Some(b)),
        ]
    );

    g.move_object(a, Zone::Graveyard);
    g.change_controller(g.object_ref(other), Q);
    let white = Action::PayResolutionMana {
        payment: [1, 0, 0, 0, 0, 0],
    };
    let black = Action::PayResolutionMana {
        payment: [0, 0, 1, 0, 0, 0],
    };
    for i in 0..7 {
        passes(&mut g);
        assert_eq!(g.actor(), Some(P));
        reject(
            &mut g,
            Action::PayResolutionMana {
                payment: [1, 0, 1, 0, 0, 0],
            },
        );
        branch(
            &mut g,
            match i {
                0 => white.clone(),
                1 => black.clone(),
                _ => Action::DeclineResolutionMana,
            },
        );
    }
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 22);
    assert_eq!(g.state.players[Q.index()].life, 18);
    // Only the surviving provider and the new artifact creature are ours.
    let next = put(&mut g, P, "Bear Cub", Zone::Hand);
    cast(&mut g, next, None);
    flows::advance(&mut g, |g| g.state.pending == Pending::Priority);
    assert_eq!(g.state.stack.len(), 3);
}

#[test]
fn extort_cast_work_scales_with_recipients_and_emitted_grants() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXTORT)]);
    for providers in [16, 80] {
        let mut g = scenario(P);
        for _ in 0..providers {
            put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        }
        // Each provider has its own instance plus one from every other provider.
        // Meter dispatch separately from the player's choice of trigger order.
        let emitted = providers * providers;
        for layered in [false, true] {
            if layered {
                // Suppress all instances on one extra recipient. The other
                // creatures now use layer-six grant slots instead of raw rules.
                let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
                let object = g.object_ref(bear);
                g.remove_abilities_exact(&[object], object, P, AnimationDuration::Permanent);
            }
            let mut child = g.clone();
            Game::limit_next_legality_check(600 * g.state.objects.len() + 80 * emitted);
            g.check_work(|| child.record_cast(P, Card::Shock, None))
                .unwrap_or_else(|| {
                    panic!("repeated grant scans for {providers} providers, layered={layered}")
                });
            assert_eq!(child.state.pending_triggers.len(), emitted);
        }
    }
}

#[test]
fn extort_shares_one_layer_pass_and_retains_provider_then_recipient_order() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXTORT)]);
    let mut g = scenario(P);
    let recipients: Vec<_> = (0..8)
        .map(|_| put(&mut g, P, "Grizzly Bears", Zone::Battlefield))
        .collect();
    let plain = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let suppressed = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    for _ in 0..64 {
        put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    }
    let object = g.object_ref(suppressed);
    g.remove_abilities_exact(&[object], object, P, AnimationDuration::Permanent);
    Game::take_creature_grant_rows();
    let actual: Vec<_> = g
        .spell_trigger_sources(P, false)
        .filter_map(|observer| {
            observer
                .grant
                .map(|grant| (grant.grantor.card, grant.recipient.card))
        })
        .collect();
    // Each provider shares the same ten candidates before excluding itself
    // and checking which grants survived the later ability removal.
    assert_eq!(
        Game::take_creature_grant_rows(),
        (g.state.objects.len(), 8 * 10)
    );
    let mut expected = Vec::new();
    for &provider in &recipients {
        for recipient in recipients.iter().copied().chain([plain]) {
            if provider != recipient {
                expected.push((provider, recipient));
            }
        }
    }
    assert_eq!(actual, expected);
}

#[test]
fn extort_follows_layer_six_timestamps_for_recipients_and_provider_removal() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EXTORT)]);
    let mut g = scenario(P);
    let first = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut g, P, "Tithe Drinker", Zone::Battlefield);
    g.remove_abilities_exact(
        &[g.object_ref(recipient)],
        g.object_ref(first),
        P,
        AnimationDuration::Permanent,
    );
    let second = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, P, "Ornithopter", Zone::Hand);
    let mut removed = g.clone();
    removed.remove_abilities_exact(
        &[removed.object_ref(second)],
        removed.object_ref(first),
        P,
        AnimationDuration::Permanent,
    );
    cast(&mut removed, spell, None);
    assert_eq!(removed.state.stack.len(), 2);
    assert_eq!(
        removed.state.stack.last().unwrap().source.unwrap().id,
        first
    );
    cast(&mut g, spell, None);
    flows::advance(&mut g, |g| g.state.pending == Pending::Priority);
    assert_eq!(g.state.stack.len(), 6);
    let grants = g
        .state
        .stack
        .iter()
        .filter(|item| item.source.unwrap().id == recipient)
        .map(|item| item.attachment_trigger.as_ref().unwrap().grantor)
        .collect::<Vec<_>>();
    assert_eq!(grants, [g.object_ref(second)]);
}

const BEARER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFrom(
            ProtectionQuality::Instants,
        )],
    }],
    ..CardRules::EMPTY
};
const CIPHER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::draw(1), Instruction::Cipher { ability: 0 }],
    ),
    triggers: &[TriggeredAbility::CIPHER],
    ..CardRules::EMPTY
};
const TARGETED: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::draw(1), Instruction::Cipher { ability: 0 }],
    ),
    ..CIPHER
};

fn encode(g: &mut Game, bearer: CardId, target: Option<CardId>) -> CardId {
    let id = put(g, P, "Opt", Zone::Hand);
    cast(g, id, target.map(Target::Card));
    passes(g);
    let object = g.object_ref(bearer);
    branch(g, Action::ChooseEffectObject { object });
    assert_eq!(g.object_view(id).zone, Zone::Exile);
    id
}

fn combat_hit(g: &Game, id: CardId, player: Player) -> DamageEvent {
    DamageEvent {
        source: g.damage_source(id),
        target: Target::Player(player),
        amount: 1,
        combat: true,
        preventable: true,
    }
}

#[test]
fn cipher_is_optional_after_resolution_and_does_not_target_the_chosen_creature() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &TARGETED), (Card::GrizzlyBears, &BEARER)]);
    let mut g = scenario(P);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let spell = put(&mut g, P, "Opt", Zone::Hand);
    let mut none = g.clone();
    cast(&mut none, spell, Some(Target::Card(enemy)));
    settle(&mut none);
    assert_eq!(none.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(none.state.players[P.index()].cards_drawn_this_turn, 1);
    let bearer = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let recipient = g.object_ref(bearer);
    cast(&mut g, spell, Some(Target::Card(enemy)));
    let mut fizzled = g.clone();
    fizzled.move_object(enemy, Zone::Hand);
    settle(&mut fizzled);
    assert_eq!(fizzled.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(fizzled.state.players[P.index()].cards_drawn_this_turn, 0);

    passes(&mut g);
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
    assert_eq!(g.state.pending, Pending::EffectChoice { player: P });
    for player in [P, Q] {
        let choice = g.observe(player).effect_choice.unwrap();
        assert_eq!(choice.kind, EffectChoiceKind::Cipher { ability: 0 });
        assert!(choice.optional);
        assert_eq!(choice.candidates, [recipient]);
    }
    for object in [
        g.object_ref(enemy),
        g.object_ref(land),
        ObjectRef {
            generation: recipient.generation + 1,
            ..recipient
        },
    ] {
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    let mut declined = g.clone();
    branch(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(spell).zone, Zone::Graveyard);
    assert!(declined.observe(P).temporary_abilities.is_empty());
    branch(&mut g, Action::ChooseEffectObject { object: recipient });
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    for player in [P, Q] {
        let view = g.observe(player);
        let grants = view.temporary_abilities;
        assert_eq!(grants.len(), 1);
        let grant = grants[0];
        assert!(grant.encoded && grant.permanent);
        assert_eq!(grant.recipient, recipient);
        assert_eq!(grant.grantor, g.object_ref(spell));
    }
    assert_eq!(g.object_view(spell).attached_to, None);
    // The only remaining creature is protected from this instant.
    g.move_object(enemy, Zone::Hand);
    g.apply_damage_batch(&[combat_hit(&g, bearer, Q)]);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    passes(&mut g);
    assert_eq!(g.state.pending, Pending::Priority);
    assert!(g.observe(P).resolution_free_casts.is_none());
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn cipher_counts_each_damaged_player_and_each_surviving_link_in_timestamp_order() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &CIPHER)]);
    let mut g = scenario(P);
    let bearer = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let first = encode(&mut g, bearer, None);
    let recipient = g.object_ref(bearer);
    g.remove_abilities_exact(&[recipient], recipient, P, AnimationDuration::EndOfTurn);
    let second = encode(&mut g, bearer, None);
    let hits = [
        combat_hit(&g, bearer, Q),
        combat_hit(&g, bearer, Q),
        combat_hit(&g, bearer, P),
    ];
    let mut suppressed = g.clone();
    suppressed.apply_damage_batch(&hits);
    assert_eq!(suppressed.state.pending_triggers.len(), 2);
    assert!(
        suppressed.state.pending_triggers.iter().all(|item| item
            .attachment_trigger
            .as_ref()
            .unwrap()
            .grantor
            == suppressed.object_ref(second))
    );
    assert_eq!(suppressed.observe(Q).temporary_abilities.len(), 2);
    g.finish_cleanup();
    assert_eq!(g.observe(P).temporary_abilities.len(), 2);
    let hits = [
        combat_hit(&g, bearer, Q),
        combat_hit(&g, bearer, Q),
        combat_hit(&g, bearer, P),
    ];
    g.apply_damage_batch(&[DamageEvent {
        combat: false,
        ..hits[0]
    }]);
    assert!(g.state.pending_triggers.is_empty());
    g.apply_damage_batch(&hits);
    let mut triggers = g
        .state
        .pending_triggers
        .iter()
        .map(|item| {
            let event = item.damage_event.unwrap();
            assert_eq!(item.source.unwrap().object, recipient);
            assert_eq!(event.dealer, Some(recipient));
            assert!(event.combat);
            (
                item.attachment_trigger.as_ref().unwrap().grantor.card,
                event.player.index(),
                event.amount,
            )
        })
        .collect::<Vec<_>>();
    triggers.sort_unstable();
    assert_eq!(
        triggers,
        [
            (first, P.index(), 1),
            (first, Q.index(), 2),
            (second, P.index(), 1),
            (second, Q.index(), 2),
        ]
    );
}

#[test]
fn cipher_cast_uses_hit_controller_after_bearer_departure_and_never_encodes_a_copy() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &CIPHER)]);
    let mut g = scenario(P);
    let bearer = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let source = encode(&mut g, bearer, None);
    let original = g.object_ref(source);
    let mut redirected = g.clone();
    let turtle = put(&mut redirected, Q, "Ancient Adamantoise", Zone::Battlefield);
    redirected.apply_damage_batch(&[combat_hit(&redirected, bearer, Q)]);
    redirected.advance_replacements(true);
    assert_eq!(redirected.object_view(turtle).damage, 1);
    assert_eq!(redirected.state.players[Q.index()].life, 20);
    assert!(redirected.state.pending_triggers.is_empty());
    g.change_controller(g.object_ref(bearer), Q);
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.apply_damage_batch(&[combat_hit(&g, bearer, P)]);
    g.prepare_triggers();
    assert_eq!(g.state.stack.last().unwrap().controller, Q);
    let mut gone = g.clone();
    gone.move_object(source, Zone::Graveyard);
    gone.move_object(source, Zone::Exile);
    assert!(gone.observe(Q).temporary_abilities.is_empty());
    settle(&mut gone);
    assert_eq!(gone.state.players[Q.index()].cards_drawn_this_turn, 0);
    gone.apply_damage_batch(&[combat_hit(&gone, bearer, P)]);
    assert!(gone.state.pending_triggers.is_empty());

    g.move_object(bearer, Zone::Hand);
    g.move_object(bearer, Zone::Battlefield);
    assert!(g.observe(P).temporary_abilities.is_empty());
    passes(&mut g);
    assert_eq!(g.state.pending, Pending::ResolutionCasts { player: Q });
    let copy = g.observe(P).resolution_free_casts.unwrap().remaining[0];
    assert_ne!(copy.card, source);
    assert_eq!(
        g.observe(Q).resolution_free_casts.unwrap().remaining,
        [copy]
    );
    assert_eq!(g.object_view(copy.card).zone, Zone::Exile);
    assert_eq!(g.object_view(copy.card).owner, Q);
    reject(
        &mut g,
        Action::CastExiledDuringResolution {
            object: original,
            face: CastFace::Normal,
        },
    );
    let mut declined = g.clone();
    branch(&mut declined, Action::FinishResolutionCasts);
    assert_eq!(declined.object_view(copy.card).zone, Zone::Outside);
    assert_eq!(declined.object_ref(source), original);
    branch(
        &mut g,
        Action::CastExiledDuringResolution {
            object: copy,
            face: CastFace::Normal,
        },
    );
    pay_if_pending(&mut g);
    assert_eq!(g.state.pending, Pending::Priority);
    let item = g.state.stack.last().unwrap();
    let cast = item.cast.unwrap();
    assert_eq!(item.controller, Q);
    assert_eq!(cast.origin, Zone::Exile);
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.payment, [0; 6]);
    settle(&mut g);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[Q.index()].spells_cast_this_turn, 1);
    assert_eq!(g.object_view(copy.card).zone, Zone::Outside);
    assert_eq!(g.object_ref(source), original);
    assert!(g.observe(Q).temporary_abilities.is_empty());
    g.apply_damage_batch(&[combat_hit(&g, bearer, Q)]);
    assert!(g.state.pending_triggers.is_empty());
}

const ENTRY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::AnyCreatureEntry,
                ability: 0,
                once: false,
            },
            Instruction::create_tokens(Card::SosPestToken, 4),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

#[test]
fn each_entry_through_cleanup_has_an_independent_draw_including_opposing_creatures() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &ENTRY)]);
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    flows::advance(&mut g, |g| g.state.pending == Pending::Priority);
    let mut entrants = g
        .state
        .stack
        .iter()
        .map(|packet| {
            assert_eq!(packet.controller, P);
            let object = packet.entering_object.unwrap();
            assert_eq!(g.object_view(object.card).card, Card::SosPestToken);
            object
        })
        .collect::<Vec<_>>();
    entrants.sort_unstable();
    entrants.dedup();
    assert_eq!(entrants.len(), 4);
    for accept in [true, false, false, true] {
        passes(&mut g);
        branch(&mut g, Action::ChooseOptional { accept });
    }
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 2);
    let opponent = put(&mut g, Q, "Bear Cub", Zone::Hand);
    let land = put(&mut g, Q, "Forest", Zone::Hand);
    g.move_object(land, Zone::Battlefield);
    assert!(g.state.pending_triggers.is_empty());
    g.move_object(opponent, Zone::Battlefield);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(
        g.state.stack[0].entering_object,
        Some(g.object_ref(opponent))
    );
    g.move_object(opponent, Zone::Hand);
    passes(&mut g);
    assert_eq!(g.actor(), Some(P));
    branch(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.state.players[P.index()].cards_drawn_this_turn, 3);
    assert_eq!(g.state.players[Q.index()].cards_drawn_this_turn, 0);
    g.finish_cleanup();
    g.move_object(opponent, Zone::Battlefield);
    assert!(g.state.pending_triggers.is_empty());
}
