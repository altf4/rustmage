//! Hidden cast origins retain their rules receipts but give the public spell a new identity.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};

const OPPONENT: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Player {
    opponent_only: true,
}));
const XANATHAR: CardRules = CardRules {
    effect: Effect::Spell(
        OPPONENT,
        &[Instruction::GrantTargetOpponentLibraryTopPlayUntilEndTurn],
    ),
    ..CardRules::EMPTY
};
const ROGUE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileAnyColorAtClassLevel(
            3,
        )],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter {
                        relation: 0,
                        other: false,
                        subtype: None,
                        keyword: Keywords::NONE,
                        attacking: false,
                        tokens: None,
                        artifact: false,
                    },
                    qualification: DamageQualification::Any,
                },
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileLibraryTopLinkedFaceDownLook {
                player: PlayerSet::DamagedPlayer,
                amount: 1,
            }],
        },
        // Verify the original exile receipt survives observation and the nested mana choice.
        TriggeredAbility {
            condition: TriggerCondition::PlayCardExiledWithSource,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};

fn exile_through_combat(game: &mut Game, player: Player, attacker: CardId) {
    game.state.pending = Pending::Attackers;
    game.state.step = Step::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    for _ in 0..48 {
        if !game.state.stack.is_empty() {
            settle(game);
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishBlockers | Action::AssignDamage { .. }
            )
        });
    }
    panic!("combat damage trigger missing for {player:?}");
}

fn public(game: &Game, viewer: Player) -> serde_json::Value {
    let mut view = game.observe(viewer);
    view.revision = 0;
    serde_json::to_value(view).unwrap()
}

fn native_proposals(game: &Game, select: impl Fn(Observation) -> SpellView) -> [SpellView; 2] {
    [Player::P0, Player::P1].map(|viewer| {
        let spell = select(game.observe(viewer));
        assert!(spell.proposed_play_links.is_none());
        spell
    })
}

fn library_with_known_candidates(player: Player) -> (Game, [CardId; 2]) {
    let mut g = scenario(player);
    let owner = player.other();
    let existing = g.state.players[owner.index()].library.clone();
    for id in existing {
        g.move_object(id, Zone::Graveyard);
    }
    let first = put(&mut g, owner, "Bubble Smuggler", Zone::Graveyard);
    let second = put(&mut g, owner, "Concealed Weapon", Zone::Graveyard);
    let public_zone = g.observe(owner);
    assert!(public_zone.objects.iter().any(|c| c.id == first));
    assert!(public_zone.objects.iter().any(|c| c.id == second));
    g.move_object(first, Zone::Library);
    g.move_object(second, Zone::Library);
    add_foreign_return(&mut g, player);
    (g, [first, second])
}

fn add_foreign_return(g: &mut Game, player: Player) {
    // An opponent-owned linked return enables normal casting checkpoints for
    // proposals whose payment could require a decision from that opponent.
    let enchantment = put(g, player, "Banishing Light", Zone::Battlefield);
    let returnee = put(g, player.other(), "Hill Giant", Zone::Exile);
    g.state.exile_links.push(ExileLink {
        ability_origin: None,
        source: g.object_ref(enchantment),
        exiled: g.object_ref(returnee),
        return_zone: Zone::Battlefield,
    });
}

fn shuffled_top(root: &Game, owner: Player, seed: u64, expected: CardId) -> Game {
    let mut branch = root.clone();
    branch.state.rng = Rng(seed);
    branch.forget_library_top(owner);
    branch.shuffle_library_cards(owner);
    assert_eq!(branch.top_library_card(owner), Some(expected));
    branch
}

fn grant_foreign_top(g: &mut Game, p: Player) {
    let grant = put(g, p, "Divination", Zone::Hand);
    cast(g, grant, Some(Target::Player(p.other())));
    settle(g);
}

fn announce(g: &mut Game, p: Player, action: Action) -> ObjectRef {
    let at = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let before = g.snapshot();
    let revision = g.revision();
    let mut indexed = g.clone();
    indexed.apply_index(p, revision, at).unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, at),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    g.observe(p).face_down_spells[0].object
}

#[test]
fn foreign_library_disguise_obscures_the_old_card_slot_after_either_hidden_shuffle() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &XANATHAR)]);
    for p in [Player::P0, Player::P1] {
        let (mut root, candidates) = library_with_known_candidates(p);
        grant_foreign_top(&mut root, p);
        let mut views = Vec::new();
        for (seed, original) in [2, 0].into_iter().zip(candidates) {
            let mut g = shuffled_top(&root, p.other(), seed, original);
            let physical = g.object_view(original).card;
            assert!(g.observe(p.other()).known_library_top[p.other().index()].is_none());
            assert_eq!(
                g.observe(p).known_library_top[p.other().index()]
                    .unwrap()
                    .object
                    .card,
                original
            );
            let checkpoint = g.snapshot();
            let handle = announce(&mut g, p, Action::AnnounceDisguise { card: original });
            assert!(!candidates.contains(&handle.card));
            assert_eq!(g.observe(p).face_down_spells[0].underlying, Some(physical));
            assert_eq!(g.observe(p.other()).face_down_spells[0].underlying, None);
            let committing = public(&g, p.other());
            let mut unsuccessful = g.clone();
            unsuccessful.finish_cast_rollback(false);
            assert_eq!(unsuccessful.snapshot(), checkpoint);
            assert_eq!(unsuccessful.top_library_card(p.other()), Some(original));
            reject(&mut g, Action::PayCosts { payment: [0; 6] });
            pay(&mut g);
            let spell = g.observe(p.other()).stack.last().unwrap().clone();
            assert_eq!(spell.source_identity().unwrap().0, handle);
            let cast = spell.cast.unwrap();
            assert!(cast.spend_any_color);
            assert_eq!(cast.origin, Zone::Library);
            settle(&mut g);
            let row = g.observe(p.other()).face_down_permanents[0];
            assert_eq!(row.object.card, handle.card);
            assert!(row.underlying.is_none());
            assert_eq!(
                g.observe(p).face_down_permanents[0].underlying,
                Some(physical)
            );
            views.push((committing, public(&g, p.other())));
            g.restore(&checkpoint).unwrap();
            assert_eq!(g.top_library_card(p.other()), Some(original));
            assert!(g.observe(p).face_down_spells.is_empty());
        }
        assert_eq!(views[0], views[1]);
    }
}

#[test]
fn public_top_and_face_up_exile_keep_their_handles_and_private_prior_look_keeps_knowledge() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &XANATHAR)]);
    let p = Player::P1;
    for route in 0..3 {
        let (mut g, [_other, id]) = library_with_known_candidates(p);
        let physical = g.object_view(id).card;
        grant_foreign_top(&mut g, p);
        if route == 0 {
            g.remember_library_top(p.other(), g.object_ref(id));
        } else if route == 1 {
            g.remember_private_library_top(p.other(), p.other(), g.object_ref(id));
        } else {
            g.move_object(id, Zone::Exile);
            g.grant_exile_play_permission(p, g.object_ref(id), false);
        }
        let handle = announce(&mut g, p, Action::AnnounceDisguise { card: id });
        if route == 1 {
            assert_ne!(handle.card, id)
        } else {
            assert_eq!(handle.card, id)
        }
        assert_eq!(
            g.observe(p.other()).face_down_spells[0].underlying,
            Some(physical)
        );
        pay(&mut g);
        settle(&mut g);
        assert_eq!(
            g.observe(p.other()).face_down_permanents[0].underlying,
            Some(physical)
        );
    }
}

#[test]
fn linked_class_disguise_consumes_the_exact_original_exile_and_transfer_keeps_actual_viewers() {
    let class_card = Card::from_name("Innkeeper's Talent").unwrap();
    let _rules = fixture_rules::activate(&[(class_card, &ROGUE)]);
    for p in [Player::P0, Player::P1] {
        let (mut root, candidates) = library_with_known_candidates(p);
        let class = put(&mut root, p, "Innkeeper's Talent", Zone::Battlefield);
        root.state.objects[class as usize].class_level = 3;
        let source = root.object_ref(class);
        let attacker = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
        root.create_tokens(
            p,
            Card::from_name("@token/b60f6cd3b44b22bd289fe4e2").unwrap(),
            1,
            false,
        );
        let treasure = root.controlled_token_ids(p).next().unwrap();
        let mut views = Vec::new();
        for (seed, original) in [2, 0].into_iter().zip(candidates) {
            let mut g = shuffled_top(&root, p.other(), seed, original);
            let physical = g.object_view(original).card;
            exile_through_combat(&mut g, p, attacker);
            g.state.step = Step::Main2;
            g.state.active = p;
            g.state.priority = p;
            g.state.pending = Pending::Priority;
            g.state.passes = 0;
            g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
            let original_ref = g.object_ref(original);
            let marker = g.observe(p.other()).face_down_exile_links[0].marker;
            assert!(
                g.can_view_hideaway(p, original_ref)
                    && !g.can_view_hideaway(p.other(), original_ref)
            );
            let action = Action::AnnounceLinkedAlternative {
                object: original_ref,
                source,
                method: CastMethod::Disguise,
            };
            let checkpoint = g.snapshot();
            let handle = announce(&mut g, p, action.clone());
            assert!(!candidates.contains(&handle.card));
            assert!(g.observe(p.other()).face_down_exile_links.is_empty());
            assert_eq!(g.observe(p.other()).face_down_spells[0].underlying, None);
            let committing = (
                public(&g, p.other()),
                native_proposals(&g, |view| view.announcing.unwrap()),
            );
            let mut unsuccessful = g.clone();
            unsuccessful.finish_cast_rollback(false);
            assert_eq!(unsuccessful.snapshot(), checkpoint);
            assert_eq!(
                unsuccessful.observe(p.other()).face_down_exile_links[0].marker,
                marker
            );
            act(
                &mut g,
                Action::ActivateMana {
                    card: treasure,
                    ability: 0,
                    payment: [0; 6],
                    counter_payment: Counters::default(),
                    production: [0; 6],
                },
            );
            let suspended = (
                public(&g, p.other()),
                native_proposals(&g, |mut view| {
                    assert_eq!(view.suspended_mana_announcements.len(), 1);
                    view.suspended_mana_announcements.pop().unwrap().item
                }),
            );
            choose(&mut g, |action| matches!(action, Action::ChooseMana { .. }));
            let life = g.state.players[p.index()].life;
            pay(&mut g);
            let spell = g
                .observe(p.other())
                .stack
                .into_iter()
                .find(|item| item.kind == StackKind::Spell)
                .unwrap();
            assert_eq!(
                spell.cast.unwrap().color_payment_source,
                Some(CastColorPaymentSource::LinkedClass {
                    object: source,
                    ability_origin: None,
                    minimum_class_level: 3,
                })
            );
            assert_eq!(spell.cast.unwrap().origin, Zone::Exile);
            assert_eq!(spell.source_identity().unwrap().0, handle);
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].life, life + 1);
            assert_eq!(
                g.observe(p).face_down_permanents[0].underlying,
                Some(physical)
            );
            assert!(
                g.observe(p.other()).face_down_permanents[0]
                    .underlying
                    .is_none()
            );
            views.push((committing, suspended, public(&g, p.other())));
            g.restore(&checkpoint).unwrap();
            assert!(g.legal_actions().contains(&action));
            assert_eq!(g.observe(p.other()).face_down_exile_links[0].marker, marker);
            assert_eq!(g.object_view(original).zone, Zone::Exile);
            // A prior player already authorized to see this exact exile keeps that knowledge.
            g.remember_face_down_exile(original_ref, 1 << p.other().index(), None);
            let handle = announce(&mut g, p, action);
            assert_ne!(handle.card, original);
            assert_eq!(
                g.observe(p.other()).face_down_spells[0].underlying,
                Some(physical)
            );
        }
        assert_eq!(views[0], views[1]);
    }
}

#[test]
fn blind_free_linked_play_releases_checkpoints_on_success_land_and_impossible_proposals() {
    let owner = Player::P0;
    let actor = owner.other();
    let insight = Card::from_name("Hauken's Insight").unwrap();
    for (physical, land_played) in [
        (Card::Divination, false),
        (Card::Forest, false),
        (Card::Forest, true),
    ] {
        let mut root = scenario(owner);
        let provider = spawn(&mut root, owner, insight, Zone::Battlefield);
        let card = spawn(&mut root, owner, physical, Zone::Library);
        let source = root.object_ref(provider);
        assert!(root.queue_trigger(&root.object_view(provider), 0));
        root.prepare_triggers();
        settle(&mut root);
        let object = root.object_ref(card);
        let marker = root.face_down_exile_marker(object).unwrap();
        root.record_control(source, actor, None);
        root.state.active = actor;
        root.state.priority = actor;
        root.state.land_played = land_played;
        root.state.players[actor.index()].mana = [0; 6];
        assert!(!root.can_view_hideaway(actor, object));
        for foreign_return in [false, true] {
            let mut g = root.clone();
            if foreign_return {
                add_foreign_return(&mut g, actor);
            }
            act(&mut g, Action::AttemptHiddenLinkedPlay { source, marker });
            if land_played {
                assert_eq!(g.state.pending, Pending::Priority);
                assert!(g.state.cast_rollback.is_none());
                assert_eq!(g.face_down_exile_marker(object), Some(marker));
                assert!(g.can_view_hideaway(owner, object) && g.can_view_hideaway(actor, object));
                assert!(g.observe(actor).linked_free_cast_uses.is_empty());
                continue;
            }
            assert_eq!(g.state.cast_rollback.is_some(), foreign_return);
            assert_eq!(
                g.state.pending,
                Pending::RevealedLinkedPlay {
                    player: actor,
                    source,
                    object
                }
            );
            if physical.is_land() {
                act(
                    &mut g,
                    Action::PlayLinkedFreeLand {
                        source,
                        object,
                        face: CastFace::Normal,
                    },
                );
                assert_eq!(g.object_view(card).zone, Zone::Battlefield);
                assert_eq!(g.object_view(card).controller, actor);
            } else {
                act(
                    &mut g,
                    Action::AnnounceLinkedFree {
                        card,
                        source,
                        face: CastFace::Normal,
                        flash_surcharge: false,
                    },
                );
                assert_eq!(g.state.cast_rollback.is_some(), foreign_return);
                pay(&mut g);
                assert_eq!(
                    g.state.stack.last().unwrap().source.unwrap().object.card,
                    card
                );
            }
            assert!(g.state.cast_rollback.is_none());
            let uses = g.observe(actor).linked_free_cast_uses;
            assert_eq!(uses.len(), 1);
            assert_eq!((uses[0].player, uses[0].source), (actor, source));
        }
    }
}
