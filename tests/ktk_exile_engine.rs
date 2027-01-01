//! Countered spells, face-filtered exile permissions and immediate cast offers.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn exile_permission_lookups_share_one_visit_for_unrelated_cards() {
    for n in [40, 171] {
        let mut game = scenario(P);
        let mut unrelated = Vec::new();
        for _ in 0..n {
            let granted = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Exile);
            game.grant_exile_free_permission(P, game.object_ref(granted));
            unrelated.push(spawn(&mut game, Q, Card::HillGiant, Zone::Exile));
        }
        Game::limit_next_legality_check(40 * game.state.objects.len());
        game.check_work(|| {
            ability_evaluation::during_visit(&game, || {
                for &id in &unrelated {
                    assert!(!game.has_exile_free_permission(P, id));
                }
            })
        })
        .expect("negative lookups must not scan every permission for each card");
    }
}

#[test]
fn permission_ranges_keep_overlapping_grants_and_refresh_after_departure() {
    let mut game = scenario(P);
    let first = spawn(&mut game, P, Card::GrizzlyBears, Zone::Exile);
    let last = spawn(&mut game, P, Card::HillGiant, Zone::Exile);
    let object = game.object_ref(first);
    game.grant_exile_free_permission(Q, game.object_ref(last));
    game.grant_exile_free_permission(P, object);
    game.grant_exile_free_permission(Q, object);
    game.grant_exile_play_permission_with_expiry(P, object, None, ExilePlayExpiry::WhileExiled);
    ability_evaluation::during_visit(&game, || {
        assert!(game.has_exile_free_permission(P, first));
        assert!(game.has_exile_free_permission(Q, first));
        assert!(game.has_printed_cost_exile_permission(P, first));
        assert!(!game.has_printed_cost_exile_permission(Q, first));
        assert!(!game.has_exile_free_permission(P, last));
        assert!(game.has_exile_free_permission(Q, last));
    });
    game.move_object(first, Zone::Hand);
    game.move_object(first, Zone::Exile);
    assert_ne!(object, game.object_ref(first));
    ability_evaluation::during_visit(&game, || {
        assert!(!game.has_exile_free_permission(P, first));
        assert!(!game.has_printed_cost_exile_permission(P, first));
        assert!(game.has_exile_free_permission(Q, last));
    });
}

#[path = "ktk_support/exile.rs"]
mod rules;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn free(card: CardId, face: CastFace) -> Action {
    Action::AnnounceExileFree {
        card,
        face,
        flash_surcharge: false,
    }
}

fn finish_free(game: &mut Game) {
    if game.state.announcing.is_some() {
        pay(game);
    }
    let spell = game.state.stack.last().unwrap();
    let cast = spell.cast.unwrap();
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.origin, Zone::Exile);
    assert_eq!(cast.payment, [0; 6]);
}

#[test]
fn lasting_cast_requires_a_successful_counter_and_the_same_card() {
    let counter = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(counter, &rules::COUNTER)]);
    for (victim, destination, instant) in [
        ("Quick Study", Zone::Exile, true),
        ("Divination", Zone::Exile, false),
        ("Grizzly Bears", Zone::Exile, false),
        ("Lightning Mare", Zone::Battlefield, false),
    ] {
        let mut game = scenario(Q);
        let original = put(&mut game, Q, victim, Zone::Hand);
        let answer = spawn(&mut game, P, counter, Zone::Hand);
        cast(&mut game, original, None);
        act(&mut game, Action::Pass);
        cast(&mut game, answer, Some(Target::Spell(original)));
        let mut gone = game.clone();
        gone.move_object(original, Zone::Exile);
        settle(&mut gone);
        assert!(gone.observe(P).exile_permissions.is_empty());

        settle(&mut game);
        assert_eq!(game.object_view(original).zone, destination);
        if destination == Zone::Battlefield {
            assert!(game.observe(P).exile_permissions.is_empty());
            continue;
        }
        let permission = game.observe(P).exile_permissions[0];
        assert_eq!(permission.object, game.object_ref(original));
        assert_eq!(permission.player, P);
        assert_eq!(permission.expiry, ExilePlayExpiry::WhileExiled);
        assert!(permission.cast_only && permission.without_paying_mana_cost);
        let action = free(original, CastFace::Normal);
        reject(&mut game, action.clone());
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(P));
        assert_eq!(game.legal_actions().contains(&action), instant);

        game.state.step = Step::End;
        game.give_priority();
        pass_pair(&mut game);
        assert_eq!(game.state.active, P);
        assert_eq!(game.state.step, Step::Upkeep);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::Draw);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::Main1);
        let mut stale = game.clone();
        stale.move_object(original, Zone::Hand);
        stale.move_object(original, Zone::Exile);
        reject(&mut stale, action.clone());
        reject(&mut game, Action::AnnounceExile { card: original });
        game.state.players[P.index()].mana = [0; 6];
        act(&mut game, action);
        finish_free(&mut game);
        assert_eq!(game.state.stack.last().unwrap().controller, P);
        settle(&mut game);
        let result = game.object_view(original);
        assert_eq!(result.owner, Q);
        if victim == "Grizzly Bears" {
            assert_eq!(result.zone, Zone::Battlefield);
            assert_eq!(result.controller, P);
        } else {
            assert_eq!(result.zone, Zone::Graveyard);
            assert_eq!(game.hand_count(P), 3);
        }
    }
}

#[test]
fn permanent_only_counter_still_sends_nonpermanent_spells_to_the_graveyard() {
    for (name, destination) in [
        ("Divination", Zone::Graveyard),
        ("Grizzly Bears", Zone::Exile),
    ] {
        let mut game = scenario(Q);
        let original = put(&mut game, Q, name, Zone::Hand);
        let answer = put(&mut game, P, "Thranduil's Decree", Zone::Hand);
        cast(&mut game, original, None);
        act(&mut game, Action::Pass);
        cast(&mut game, answer, Some(Target::Spell(original)));
        settle(&mut game);
        assert_eq!(game.object_view(original).zone, destination);
        assert_eq!(
            game.has_exile_free_permission(P, original),
            destination == Zone::Exile
        );
    }
}

#[test]
fn a_face_up_trigger_survives_its_source_and_does_not_grant_a_land_play() {
    use rustmage_core::cards::authored::{CardExtras, CardRules, one};
    const COST: ManaCost = ManaCost::with_symbols(1, &[ChoiceColor::Green]);
    const TURN_UP: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            morph: Some(MorphSpec {
                mana: COST,
                megamorph: false,
            }),
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfTurnedFaceUp,
            targets: one(TargetRule::SPELL),
            program: &[Instruction::CounterExileCast],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TURN_UP)]);
    let mut game = scenario(P);
    let morph = spawn(&mut game, P, Card::GrizzlyBears, Zone::Hand);
    act(&mut game, Action::AnnounceMorph { card: morph });
    pay(&mut game);
    settle(&mut game);
    let object = game.observe(Q).face_down_permanents[0].object;
    let victim = put(
        &mut game,
        P,
        "Kazandu Mammoth // Kazandu Valley",
        Zone::Hand,
    );
    cast(&mut game, victim, None);
    act(&mut game, Action::BeginMorphFaceUp { object, cost: COST });
    choose(&mut game, |a| matches!(a, Action::PayFaceUp { .. }));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(victim),
        },
    );
    game.move_object(object.card, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
    reject(&mut game, Action::PlayLandBack { card: victim });
    reject(&mut game, free(victim, CastFace::Back));
    assert!(
        game.legal_actions()
            .contains(&free(victim, CastFace::Normal))
    );
}

#[test]
fn countered_copies_grant_nothing_and_face_down_spells_reveal_only_on_departure() {
    use rustmage_core::cards::authored::one;
    const COPY: authored::CardRules = authored::CardRules {
        effect: Effect::Spell(
            one(TargetRule::SPELL),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..authored::CardRules::EMPTY
    };
    let counter = Card::from_name("Opt").unwrap();
    let copier = Card::from_name("Negate").unwrap();
    let _rules = fixture_rules::activate(&[(counter, &rules::COUNTER), (copier, &COPY)]);
    let mut game = scenario(Q);
    let creature = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Hand);
    let duplicate = spawn(&mut game, Q, copier, Zone::Hand);
    cast(&mut game, creature, None);
    cast(&mut game, duplicate, Some(Target::Spell(creature)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let copy_target = Target::Stack(copy.id);
    act(&mut game, Action::Pass);
    let answer = spawn(&mut game, P, counter, Zone::Hand);
    cast(&mut game, answer, Some(copy_target));
    settle(&mut game);
    assert!(game.observe(P).exile_permissions.is_empty());
    assert!(game.on_battlefield(creature));

    let mut game = scenario(Q);
    let morph = put(&mut game, Q, "Stratus Dancer", Zone::Hand);
    let answer = spawn(&mut game, P, counter, Zone::Hand);
    act(&mut game, Action::AnnounceMorph { card: morph });
    pay(&mut game);
    let hidden = game.observe(P).face_down_spells[0];
    assert_eq!(hidden.underlying, None);
    act(&mut game, Action::Pass);
    cast(&mut game, answer, Some(Target::Spell(hidden.object.card)));
    assert_eq!(game.observe(P).face_down_spells[0].underlying, None);
    settle(&mut game);
    let card = game.observe(P).exile_permissions[0].object.card;
    assert_eq!(game.object_view(card).card.name(), "Stratus Dancer");
    assert!(game.observe(P).face_down_spells.is_empty());
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceMorph { card });
}

#[test]
fn free_noncreature_permission_obeys_face_types_timing_and_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &rules::NONCREATURES)]);
    for player in [P, Q] {
        let mut game = scenario(player);
        let [adventure, artifact_creature, land, sorcery] = [
            "Frolicking Familiar",
            "Ornithopter",
            "Mountain",
            "Damnable Pact",
        ]
        .map(|name| put(&mut game, player, name, Zone::Library));
        let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        let view = game.observe(player);
        assert_eq!(view.exile_permissions.len(), 4);
        assert!(
            view.exile_permissions
                .iter()
                .all(|p| p.cast_only && p.without_paying_mana_cost && p.free_cast_noncreature_only)
        );
        for card in [adventure, artifact_creature, land] {
            reject(&mut game, free(card, CastFace::Normal));
            reject(&mut game, Action::AnnounceExile { card });
        }
        reject(&mut game, Action::PlayLand { card: land });
        reject(&mut game, Action::AnnounceAdventure { card: adventure });
        let normal = free(sorcery, CastFace::Normal);
        let alternate = free(adventure, CastFace::Adventure);
        assert!(game.legal_actions().contains(&normal));
        let mut independent = game.clone();
        independent.grant_exile_free_permission_until_end(
            player,
            independent.object_ref(artifact_creature),
        );
        assert!(
            independent
                .legal_actions()
                .contains(&free(artifact_creature, CastFace::Normal))
        );
        reject(&mut independent, free(adventure, CastFace::Normal));
        put(
            &mut independent,
            player.other(),
            "Drannith Magistrate",
            Zone::Battlefield,
        );
        reject(&mut independent, alternate.clone());
        game.state.step = Step::BeginCombat;
        game.give_priority();
        reject(&mut game, normal);
        assert!(game.legal_actions().contains(&alternate));
        let mut stale = game.clone();
        stale.move_object(adventure, Zone::Hand);
        stale.move_object(adventure, Zone::Exile);
        reject(&mut stale, alternate.clone());
        let mut expired = game.clone();
        expired.state.step = Step::End;
        expired.give_priority();
        pass_pair(&mut expired);
        assert!(expired.observe(player).exile_permissions.is_empty());
        assert_eq!(expired.object_view(adventure).zone, Zone::Exile);
        game.state.players[player.index()].mana = [0; 6];
        act(&mut game, alternate);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        finish_free(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.other().index()].life, 19);
    }
}

#[test]
fn free_noncreature_cast_keeps_mandatory_costs_and_sets_x_to_zero() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &rules::NONCREATURES)]);
    let mut game = scenario(P);
    let [rites, scrutiny, boots, morph] = [
        "Village Rites",
        "Silver Scrutiny",
        "Swiftfoot Boots",
        "Stratus Dancer",
    ]
    .map(|name| put(&mut game, P, name, Zone::Library));
    let offer = spawn(&mut game, P, Card::Divination, Zone::Hand);
    cast(&mut game, offer, None);
    settle(&mut game);
    reject(&mut game, free(rites, CastFace::Normal));
    reject(&mut game, Action::AnnounceMorph { card: morph });
    assert!(
        game.legal_actions()
            .contains(&free(boots, CastFace::Normal))
    );
    let donor = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];
    act(&mut game, free(scrutiny, CastFace::Normal));
    reject(&mut game, Action::ChooseX { value: 1 });
    finish_free(&mut game);
    assert_eq!(game.state.stack.last().unwrap().x, Some(0));
    settle(&mut game);
    act(&mut game, free(rites, CastFace::Normal));
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    finish_free(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.hand_count(P), 2);
}

fn exile_x(game: &mut Game, amount: u32) {
    let spell = put(game, P, "Damnable Pact", Zone::Hand);
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseX { value: amount });
    reject(
        game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(game);
    pass_pair(game);
}

fn immediate(game: &Game, card: CardId, face: CastFace) -> Action {
    Action::CastExiledDuringResolution {
        object: game.object_ref(card),
        face,
    }
}

#[test]
fn immediate_exile_x_uses_the_chosen_limit_for_each_spell_even_with_a_short_library() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Damnable Pact").unwrap(), &rules::EXILE_X)]);
    let mut game = scenario(P);
    for &id in &game.state.players[Q.index()].library.clone() {
        game.move_object(id, Zone::Graveyard);
    }
    let [first, second, land] =
        ["Hill Giant", "Hill Giant", "Island"].map(|name| put(&mut game, Q, name, Zone::Library));
    let unrelated = spawn(&mut game, Q, Card::GrizzlyBears, Zone::Exile);
    let mut zero = game.clone();
    exile_x(&mut zero, 0);
    assert!(zero.state.stack.is_empty());
    assert_eq!(zero.state.pending, Pending::Priority);
    assert_eq!(zero.object_view(land).zone, Zone::Library);

    exile_x(&mut game, 4);
    assert_eq!(game.state.pending, Pending::ResolutionCasts { player: P });
    for card in [land, unrelated] {
        let excluded = immediate(&game, card, CastFace::Normal);
        reject(&mut game, excluded);
    }
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(first).zone, Zone::Exile);
    reject(&mut decline, free(first, CastFace::Normal));
    let mut stale = game.clone();
    stale.move_object(first, Zone::Hand);
    stale.move_object(first, Zone::Exile);
    let fresh = immediate(&stale, first, CastFace::Normal);
    reject(&mut stale, fresh);
    for card in [second, first] {
        let action = immediate(&game, card, CastFace::Normal);
        act(&mut game, action);
        finish_free(&mut game);
    }
    act(&mut game, Action::FinishResolutionCasts);
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(game.state.stack.last().unwrap().source.unwrap().id, first);
    settle(&mut game);
    for card in [first, second] {
        assert_eq!(game.object_view(card).controller, P);
        assert_eq!(game.object_view(card).owner, Q);
    }
}

#[test]
fn immediate_limit_checks_the_chosen_face_and_each_additional_cost() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Damnable Pact").unwrap(), &rules::EXILE_X)]);
    let mut game = scenario(P);
    let donor = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let familiar = put(&mut game, Q, "Frolicking Familiar", Zone::Library);
    let rites = put(&mut game, Q, "Village Rites", Zone::Library);
    exile_x(&mut game, 2);
    let front = immediate(&game, familiar, CastFace::Normal);
    let adventure = immediate(&game, familiar, CastFace::Adventure);
    let sacrifice = immediate(&game, rites, CastFace::Normal);
    reject(&mut game, front);
    let mut unfunded = game.clone();
    unfunded.move_object(donor, Zone::Graveyard);
    reject(&mut unfunded, sacrifice.clone());
    act(&mut game, sacrifice);
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    finish_free(&mut game);
    act(&mut game, adventure);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    finish_free(&mut game);
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 19);
    assert_eq!(game.hand_count(P), 2);
}
