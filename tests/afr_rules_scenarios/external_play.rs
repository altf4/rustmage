use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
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
const CAST_OWN_CREATURES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastFromLibraryTopIf {
            filter: CastFilter::Creature,
            value: StatValue::SourceClassLevelAtLeast(3),
            minimum: 1,
        }],
    }],
    ..CardRules::EMPTY
};
const WISH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantOutsidePlayUntilEndTurn],
    ),
    ..CardRules::EMPTY
};
const MONK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantExiledResultCastAfterCastingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
const CLASS_LEVEL: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::ClassLevelExactly(1),
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    sorcery: true,
    once_per_turn: false,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GainClassLevel(2)],
};
const ROGUE: CardRules = CardRules {
    activated: &[
        CLASS_LEVEL,
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            program: &[Instruction::GainClassLevel(3)],
            ..CLASS_LEVEL
        },
    ],
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileAnyColorAtClassLevel(
            3,
        )],
    }],
    triggers: &[TriggeredAbility {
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
    }],
    ..CardRules::EMPTY
};

fn raise_class(game: &mut Game, player: Player, card: CardId) {
    game.state.players[player.index()].mana = [0, 2, 0, 0, 0, 0];
    for ability in [0, 1] {
        act(
            game,
            Action::Activate {
                card,
                ability,
                target: None,
                counter_payment: Counters::default(),
                payment: [0, 1, 0, 0, 0, 0],
            },
        );
        settle(game);
    }
    assert_eq!(game.state.objects[card as usize].class_level, 3);
}

fn main_phase(game: &mut Game, player: Player) {
    game.state.active = player;
    game.state.priority = player;
    game.state.step = Step::Main2;
    game.state.pending = Pending::Priority;
    game.state.passes = 0;
}

fn known_top(game: &Game, viewer: Player, owner: Player) -> Option<ObjectRef> {
    game.observe(viewer).known_library_top[owner.index()].map(|row| row.object)
}

#[test]
fn identical_library_tops_keep_their_separate_mana_permissions_in_both_object_orders() {
    let class = Card::from_name("Innkeeper's Talent").unwrap();
    let _scope =
        fixture_rules::activate(&[(Card::Divination, &XANATHAR), (class, &CAST_OWN_CREATURES)]);
    let p = Player::P0;
    for owners in [[p, p.other()], [p.other(), p]] {
        let mut game = scenario(p);
        let provider = spawn(&mut game, p, class, Zone::Battlefield);
        game.state.objects[provider as usize].class_level = 3;
        let mut tops = [0; 2];
        for owner in owners {
            tops[owner.index()] = put(&mut game, owner, "Grizzly Bears", Zone::Library);
        }
        let grant = put(&mut game, p, "Divination", Zone::Hand);
        cast(&mut game, grant, Some(Target::Player(p.other())));
        settle(&mut game);
        game.state.players[p.index()].mana = [0; 6];
        let red = [
            put(&mut game, p, "Mountain", Zone::Battlefield),
            put(&mut game, p, "Mountain", Zone::Battlefield),
        ];
        let own = Action::AnnounceCast {
            card: tops[p.index()],
        };
        let foreign = Action::AnnounceCast {
            card: tops[p.other().index()],
        };
        let legal = game.legal_actions();
        assert!(!legal.contains(&own));
        assert!(legal.contains(&foreign));
        reject(&mut game, own);
        let before = game.snapshot();
        let mut indexed = apply_both(&mut game, p, foreign);
        for land in red {
            act(&mut game, Action::TapMana { card: land });
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(tops[p.other().index()]).controller, p);
        assert_eq!(game.object_view(tops[p.index()]).zone, Zone::Library);
        indexed.restore(&before).unwrap();
        assert_eq!(indexed.legal_actions(), legal);
    }
}

fn apply_both(game: &mut Game, player: Player, action: Action) -> Game {
    let mut branch = game.clone();
    let index = branch
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    branch
        .apply_index(player, branch.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), branch.snapshot());
    branch
}

#[test]
fn target_library_permission_hides_changing_tops_and_tracks_owners_through_cast_and_land_plays() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &XANATHAR)]);
    for player in [Player::P0, Player::P1] {
        let owner = player.other();
        let mut game = scenario(player);
        let land = put(&mut game, owner, "Forest", Zone::Library);
        let creature = put(&mut game, owner, "Pterafractyl", Zone::Library);
        let grant = put(&mut game, player, "Divination", Zone::Hand);
        let opponent_spell = put(&mut game, owner, "Shock", Zone::Hand);
        cast(&mut game, grant, Some(Target::Player(owner)));
        settle(&mut game);
        game.move_object(grant, Zone::Exile);
        assert_eq!(
            known_top(&game, player, owner),
            Some(game.object_ref(creature))
        );
        assert_eq!(known_top(&game, owner, owner), None);
        assert!(game.observe(owner).casting_prohibited);
        act(&mut game, Action::Pass);
        reject(
            &mut game,
            Action::AnnounceCast {
                card: opponent_spell,
            },
        );
        game.state.priority = player;
        game.state.passes = 0;
        game.state.players[player.index()].mana = [3, 0, 0, 0, 0, 0];
        let before = game.snapshot();
        let mut indexed = apply_both(&mut game, player, Action::AnnounceCast { card: creature });
        assert_eq!(known_top(&game, player, owner), None);
        assert_eq!(known_top(&game, owner, owner), None);
        act(&mut game, Action::ChooseX { value: 1 });
        act(
            &mut game,
            Action::PayCosts {
                payment: [3, 0, 0, 0, 0, 0],
            },
        );
        assert_eq!(known_top(&game, player, owner), Some(game.object_ref(land)));
        assert_eq!(known_top(&game, owner, owner), None);
        settle(&mut game);
        assert_eq!(game.object_view(creature).controller, player);
        assert_eq!(game.object_view(creature).owner, owner);
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
        act(&mut game, Action::PlayLand { card: land });
        assert_eq!(game.object_view(land).controller, player);
        assert_eq!(game.object_view(land).owner, owner);
        let next = game.state.players[owner.index()]
            .library
            .last()
            .copied()
            .unwrap();
        reject(&mut game, Action::PlayLand { card: next });
        game.finish_cleanup();
        assert!(!game.observe(owner).casting_prohibited);
        assert!(known_top(&game, player, owner).is_none());
        indexed.restore(&before).unwrap();
        assert_eq!(
            known_top(&indexed, player, owner),
            Some(indexed.object_ref(creature))
        );
    }
}

#[test]
fn target_opponent_must_still_be_legal_to_grant_any_library_rights() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &XANATHAR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let grant = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, grant, Some(Target::Player(p.other())));
    g.state.players[p.other().index()].hexproof_until_end_turn = true;
    settle(&mut g);
    assert!(known_top(&g, p, p.other()).is_none());
    assert!(!g.observe(p.other()).casting_prohibited);
}

fn outside_game(player: Player) -> Game {
    let mut pools = [Vec::new(), Vec::new()];
    pools[player.index()] = vec![
        Card::Shock,
        Card::Forest,
        Card::from_name("Bear Cub").unwrap(),
    ];
    let configured = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 60], vec![Card::Forest; 60]],
            seed: 20261023,
            starting_player: player,
            deck_rules: DeckRules::Constructed,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::ConstructedSideboard,
            pools,
        },
    )
    .unwrap();
    let mut game = scenario(player);
    game.state.outside_game = configured.state.outside_game;
    game
}

fn select_pool(index: u16) -> Action {
    Action::SelectGrantedOutsidePlay {
        selection: outside_choices::Selection::Pool(index),
    }
}

#[test]
fn each_resolved_outside_grant_pays_for_one_ordinary_play_with_hidden_cancel_and_restore() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &WISH),
        (Card::from_name("Opt").unwrap(), &COPY),
    ]);
    let p = Player::P1;
    let mut game = outside_game(p);
    let source = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, source, None);
    let copier = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, copier, Some(Target::Spell(source)));
    settle(&mut game);
    assert_eq!(
        game.observe(p).players[p.index()].outside_plays_remaining,
        2
    );
    let before = game.snapshot();
    let mut branch = apply_both(&mut game, p, select_pool(0));
    assert!(game.observe(p.other()).actions.is_empty());
    assert!(game.observe(p.other()).owned_outside.is_none());
    assert!(
        game.observe(p.other())
            .objects
            .iter()
            .all(|row| row.card != Card::Shock)
    );
    act(&mut game, Action::CancelOutsideSourcePlay);
    assert_eq!(game.snapshot(), before);
    act(&mut game, select_pool(1));
    act(&mut game, Action::PlaySelectedOutsideLand);
    assert_eq!(
        game.observe(p).players[p.index()].outside_plays_remaining,
        1
    );
    act(&mut game, select_pool(0));
    act(
        &mut game,
        Action::AnnounceSelectedOutsideSpell {
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
    assert_eq!(
        game.observe(p).players[p.index()].outside_plays_remaining,
        0
    );
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::SelectGrantedOutsidePlay { .. }))
    );
    branch.restore(&before).unwrap();
    let mut controlled = branch.clone();
    controlled.schedule_player_control(p, p.other(), false);
    controlled.begin_player_control_turn();
    assert!(
        !controlled
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::SelectGrantedOutsidePlay { .. }))
    );
    assert!(
        controlled
            .observe(p.other())
            .owned_outside
            .is_none_or(|pools| pools[p.index()].is_none())
    );
    branch.state.step = Step::Upkeep;
    branch.state.players[p.index()].mana = [0; 6];
    reject(&mut branch, select_pool(0));
    branch.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    assert!(branch.legal_actions().contains(&select_pool(0)));
    reject(&mut branch, select_pool(1));
    reject(&mut branch, select_pool(2));
    branch.finish_cleanup();
    assert_eq!(
        branch.observe(p).players[p.index()].outside_plays_remaining,
        0
    );
}

#[test]
fn paying_foreign_library_costs_as_any_color_does_not_replace_a_colorless_symbol() {
    use rustmage_core::cards::authored::CardExtras;
    const COLORLESS: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        extras: &CardExtras {
            cost_alternatives: &[ManaCost {
                colored: [0, 0, 0, 0, 0, 1],
                generic: 0,
            }],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::Divination, &XANATHAR),
        (Card::from_name("Serra Angel").unwrap(), &COLORLESS),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let card = put(&mut game, p.other(), "Serra Angel", Zone::Library);
    let grant = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, grant, Some(Target::Player(p.other())));
    settle(&mut game);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    assert!(!game.legal_actions().iter().any(|a| matches!(a, Action::Cast { card: id, .. } | Action::AnnounceCast { card: id } if *id == card)));
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    choose(
        &mut game,
        |a| matches!(a, Action::Cast { card: id, .. } | Action::AnnounceCast { card: id } if *id == card),
    );
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(&mut game, |a| matches!(a, Action::ChooseSpellCost { .. }));
    }
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(card).controller, p);
}

#[test]
fn modal_land_back_uses_the_same_land_allowance_from_outside_and_a_foreign_library() {
    let outside_grant = Card::from_name("Opt").unwrap();
    let back = Card::from_name("Rogue's Passage").unwrap();
    let scope = fixture_rules::activate(&[(Card::Divination, &XANATHAR), (outside_grant, &WISH)]);
    scope.pair_faces(Card::from_name("Bear Cub").unwrap(), back);
    let p = Player::P0;
    let mut game = outside_game(p);
    let grant = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    let foreign = put(&mut game, p.other(), "Bear Cub", Zone::Library);
    let target_grant = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, target_grant, Some(Target::Player(p.other())));
    settle(&mut game);
    game.state.players[p.index()].mana = [0; 6];
    let mut outside = game.clone();
    act(&mut game, Action::PlayLandBack { card: foreign });
    assert_eq!(game.object_view(foreign).card, back);
    assert_eq!(game.object_view(foreign).controller, p);
    reject(&mut game, select_pool(2));
    act(&mut outside, select_pool(2));
    let chosen = outside.state.outside_play.as_ref().unwrap().object.card;
    act(&mut outside, Action::PlayLandBack { card: chosen });
    assert_eq!(outside.object_view(chosen).card, back);
    assert_eq!(
        outside.observe(p).players[p.index()].outside_plays_remaining,
        0
    );
    reject(&mut outside, Action::PlayLandBack { card: foreign });
}

fn exile_through_combat(game: &mut Game, player: Player, attacker: CardId) {
    game.state.pending = Pending::Attackers;
    game.state.step = Step::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    let mut triggered = false;
    for _ in 0..48 {
        triggered |= !game.state.stack.is_empty();
        if triggered && game.state.stack.is_empty() && game.state.pending == Pending::Priority {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::FinishBlockers
                    | Action::AssignDamage { .. }
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("combat damage trigger missing for {player:?}");
}

#[test]
fn class_level_and_controller_gate_play_while_original_look_and_hidden_markers_persist() {
    let _scope =
        fixture_rules::activate(&[(Card::from_name("Stormchaser's Talent").unwrap(), &ROGUE)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let class = put(&mut game, p, "Stormchaser's Talent", Zone::Battlefield);
        let source = game.object_ref(class);
        let attacker = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let card = put(&mut game, p.other(), "Grizzly Bears", Zone::Library);
        exile_through_combat(&mut game, p, attacker);
        let object = game.object_ref(card);
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert!(game.can_view_hideaway(p, object));
        assert!(!game.can_view_hideaway(p.other(), object));
        main_phase(&mut game, p);
        let announce = Action::AnnounceLinkedPaid {
            source,
            object,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        reject(&mut game, announce.clone());
        raise_class(&mut game, p, class);
        game.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
        let before = game.snapshot();
        let mut branch = apply_both(&mut game, p, announce.clone());
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(card).controller, p);
        branch.restore(&before).unwrap();
        branch.record_control(source, p.other(), None);
        main_phase(&mut branch, p.other());
        branch.state.players[p.other().index()].mana = [2, 0, 0, 0, 0, 0];
        assert!(branch.can_view_hideaway(p, object));
        assert!(!branch.can_view_hideaway(p.other(), object));
        reject(&mut branch, announce.clone());
        choose(
            &mut branch,
            |action| matches!(action, Action::AttemptHiddenLinkedPlay { source: s, .. } if *s == source),
        );
        assert_eq!(
            branch.state.pending,
            Pending::RevealedLinkedPlay {
                player: p.other(),
                source,
                object
            }
        );
        act(&mut branch, announce.clone());
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(card).controller, p.other());
        branch.restore(&before).unwrap();
        branch.move_object(class, Zone::Exile);
        branch.move_object(class, Zone::Battlefield);
        raise_class(&mut branch, p, class);
        assert!(branch.can_view_hideaway(p, object));
        assert!(!branch.can_view_hideaway(p.other(), object));
        reject(&mut branch, announce);
    }
}

#[test]
fn each_rogue_class_has_a_public_exile_pile_with_private_card_identities() {
    let class = Card::from_name("Stormchaser's Talent").unwrap();
    let _scope = fixture_rules::activate(&[(class, &ROGUE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let sources = [0, 1].map(|_| {
            let id = spawn(&mut game, player, class, Zone::Battlefield);
            game.object_ref(id)
        });
        let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let hidden = ["Grizzly Bears", "Island"]
            .map(|name| put(&mut game, player.other(), name, Zone::Library));
        exile_through_combat(&mut game, player, attacker);
        let informed = game.observe(player);
        let public = game.observe(player.other());
        assert_eq!(informed.face_down_exile_links, public.face_down_exile_links);
        assert_eq!(public.face_down_exile_links.len(), 2);
        assert_ne!(
            public.face_down_exile_links[0].marker,
            public.face_down_exile_links[1].marker
        );
        assert!(public.linked_exile.is_empty());
        assert!(public.objects.iter().all(|row| !hidden.contains(&row.id)));
        for source in sources {
            let pile = public
                .face_down_exile_links
                .iter()
                .find(|row| row.source == source)
                .unwrap();
            let link = informed
                .linked_exile
                .iter()
                .find(|row| row.source == source)
                .unwrap();
            assert_eq!(pile.owner, player.other());
            assert!(hidden.contains(&link.exiled.card));
            assert_eq!(game.face_down_exile_marker(link.exiled), Some(pile.marker));
        }
    }
}

#[test]
fn a_stolen_class_commits_to_disguise_before_the_new_controller_sees_the_card() {
    let class = Card::from_name("Stormchaser's Talent").unwrap();
    let smuggler = Card::from_name("Bubble Smuggler").unwrap();
    let _scope = fixture_rules::activate(&[(class, &ROGUE)]);
    for original in [Player::P0, Player::P1] {
        let actor = original.other();
        let mut public_actions = None;
        let mut restricted_actions = None;
        for hidden in [smuggler, Card::Forest] {
            let mut game = scenario(original);
            let class = spawn(&mut game, original, class, Zone::Battlefield);
            let attacker = put(&mut game, original, "Hill Giant", Zone::Battlefield);
            let card = spawn(&mut game, actor, hidden, Zone::Library);
            exile_through_combat(&mut game, original, attacker);
            main_phase(&mut game, original);
            raise_class(&mut game, original, class);
            let source = game.object_ref(class);
            let object = game.object_ref(card);
            game.record_control(source, actor, None);
            main_phase(&mut game, actor);
            game.state.players[actor.index()].mana = [0, 3, 0, 0, 0, 0];
            assert!(!game.can_view_hideaway(actor, object));
            let marker = game.face_down_exile_marker(object).unwrap();
            let disguise = Action::AttemptHiddenLinkedDisguise { source, marker };
            let normal = Action::AttemptHiddenLinkedPlay { source, marker };
            let actions = (
                game.observe(actor).actions,
                check_partial_menu(&game, &disguise),
                check_partial_menu(&game, &normal),
            );
            if let Some(previous) = &public_actions {
                assert_eq!(previous, &actions);
            }
            public_actions = Some(actions);
            let known_method = Action::AnnounceLinkedAlternative {
                object,
                source,
                method: CastMethod::Disguise,
            };
            reject(&mut game, known_method.clone());
            let mut mistimed = game.clone();
            mistimed.state.step = Step::End;
            reject(&mut mistimed, disguise.clone());
            assert!(!mistimed.can_view_hideaway(actor, object));
            let mut restricted = game.clone();
            restricted.prohibit_opponent_cast_value(original, 0);
            reject(&mut restricted, disguise.clone());
            assert!(!restricted.can_view_hideaway(actor, object));
            let mut discounted = game.clone();
            discounted.state.players[actor.index()].mana = [0; 6];
            reject(&mut discounted, disguise.clone());
            let visible = [
                restricted.observe(actor).actions,
                discounted.observe(actor).actions,
            ];
            if let Some(previous) = &restricted_actions {
                assert_eq!(previous, &visible);
            }
            restricted_actions = Some(visible);
            discounted.grant_face_down_spell_reduction(actor, 2);
            reject(&mut discounted, disguise.clone());
            put(&mut discounted, actor, "Mountain", Zone::Battlefield);
            assert!(discounted.legal_actions().contains(&disguise));
            assert!(!discounted.can_view_hideaway(actor, object));
            let snapshot = game.snapshot();
            let mut branch = apply_both(&mut game, actor, disguise);
            if hidden == smuggler {
                pay(&mut game);
                let item = game.state.stack.last().unwrap();
                assert_eq!(item.cast.unwrap().method, CastMethod::Disguise);
                assert_eq!(
                    item.source.unwrap().card,
                    Card::from_name("@face-down/disguise").unwrap()
                );
                assert_eq!(
                    game.observe(actor).face_down_spells[0].underlying,
                    Some(smuggler)
                );
            } else {
                assert_eq!(game.state.pending, Pending::Priority);
                assert_eq!(game.object_view(card).zone, Zone::Exile);
                assert!(!game.can_view_hideaway(actor, object));
                assert_eq!(game.face_down_exile_marker(object), Some(marker));
            }
            branch.restore(&snapshot).unwrap();
            act(&mut branch, normal);
            assert!(branch.can_view_hideaway(actor, object));
            assert_eq!(
                branch.state.pending,
                Pending::RevealedLinkedPlay {
                    player: actor,
                    source,
                    object
                }
            );
            reject(&mut branch, known_method);
            if hidden == smuggler {
                act(
                    &mut branch,
                    Action::AnnounceLinkedPaid {
                        source,
                        object,
                        face: CastFace::Normal,
                        flash_surcharge: false,
                    },
                );
                pay(&mut branch);
                assert_eq!(
                    branch.state.stack.last().unwrap().source.unwrap().card,
                    smuggler
                );
            } else {
                act(
                    &mut branch,
                    Action::PlayLinkedPaidLand {
                        source,
                        object,
                        face: CastFace::Normal,
                    },
                );
                assert_eq!(branch.object_view(card).zone, Zone::Battlefield);
            }
        }
    }
}

#[test]
fn blind_disguise_skips_other_eligible_piles_of_the_same_class() {
    let p = Player::P0;
    let class = Card::from_name("Stormchaser's Talent").unwrap();
    let smuggler = Card::from_name("Bubble Smuggler").unwrap();
    let _scope = fixture_rules::activate(&[(class, &ROGUE)]);
    let mut game = scenario(p);
    let id = spawn(&mut game, p, class, Zone::Battlefield);
    raise_class(&mut game, p, id);
    let source = game.object_ref(id);
    game.state.players[p.index()].mana = [0, 3, 0, 0, 0, 0];

    // Alternate piles the current and former controller may look at.
    let mut add_pile = |viewer: Player, card| {
        let id = spawn(&mut game, viewer.other(), card, Zone::Exile);
        let object = game.object_ref(id);
        game.record_linked_face_down_pile(object, 1 << viewer.index(), Some(source));
        game.link_exile_to_ability(source, None, object);
        object
    };
    let earlier = 64;
    for i in 0..earlier {
        add_pile(if i % 2 == 0 { p } else { p.other() }, Card::Forest);
    }
    let object = add_pile(p.other(), smuggler);
    let marker = game.face_down_exile_marker(object).unwrap();
    let disguise = Action::AttemptHiddenLinkedDisguise { source, marker };
    check_partial_menu(&game, &disguise);

    // A raw request should fund only the selected pile.
    Game::limit_next_legality_check(1024 + 64 * earlier);
    act(&mut game, disguise);
    pay(&mut game);
    assert_eq!(
        game.observe(p).face_down_spells[0].underlying,
        Some(smuggler)
    );
}

#[test]
fn hostile_mana_payment_restores_the_stolen_class_pile_and_each_proposals_visibility() {
    let original = Player::P1;
    let caster = original.other();
    let class = Card::from_name("Stormchaser's Talent").unwrap();
    let treasure_aura = Card::from_name("Pacifism").unwrap();
    let _scope = fixture_rules::activate(&[
        (class, &ROGUE),
        (treasure_aura, &super::white_blue_objects::TREASURE_AURA),
    ]);
    let mut game = scenario(original);
    for _ in 0..2 {
        spawn(&mut game, original, class, Zone::Battlefield);
    }
    let attacker = put(&mut game, original, "Hill Giant", Zone::Battlefield);
    let witness = put(&mut game, original, "Witness Protection", Zone::Hand);
    cast(&mut game, witness, Some(Target::Card(attacker)));
    settle(&mut game);
    let physical = Card::from_name("Sanguine Savior").unwrap();
    let savior = spawn(&mut game, caster, physical, Zone::Library);
    exile_through_combat(&mut game, original, attacker);
    let hidden = game.object_ref(savior);
    let marker = game.face_down_exile_marker(hidden).unwrap();
    let piles = game.observe(caster).face_down_exile_links;
    assert_eq!(piles.len(), 2);
    let source = piles
        .iter()
        .find(|pile| pile.marker == marker)
        .unwrap()
        .source;
    let other_pile = *piles.iter().find(|pile| pile.marker != marker).unwrap();
    let sibling = game.linked_exile_for_origin(other_pile.source, None)[0];
    main_phase(&mut game, original);
    raise_class(&mut game, original, source.card);
    main_phase(&mut game, caster);
    game.state.players[caster.index()].mana = [8; 6];
    let theft = put(&mut game, caster, "Confiscate", Zone::Hand);
    cast(&mut game, theft, Some(Target::Card(source.card)));
    settle(&mut game);
    assert_eq!(game.object_view(source.card).controller, caster);
    assert!(!game.can_view_hideaway(caster, hidden));

    let prison = put(&mut game, caster, "Banishing Light", Zone::Hand);
    cast(&mut game, prison, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(witness),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(witness).zone, Zone::Exile);
    let grant = spawn(&mut game, caster, treasure_aura, Zone::Hand);
    cast(&mut game, grant, Some(Target::Card(prison)));
    settle(&mut game);
    let elf = put(&mut game, caster, "Llanowar Elves", Zone::Battlefield);
    let floating = [0, 1, 0, 0, 0, 0];
    game.state.players[caster.index()].mana = floating;
    let disguise = Action::AttemptHiddenLinkedDisguise { source, marker };
    reject(
        &mut game,
        Action::AttemptHiddenLinkedDisguise {
            source,
            marker: other_pile.marker,
        },
    );
    let sacrifice = Action::TapGrantedMana {
        card: prison,
        grantor: game.object_ref(grant),
        production: floating,
    };
    let silence_elf = Action::ChooseAuraAttachment {
        object: game.object_ref(elf),
    };
    let face_up = Action::AnnounceLinkedPaid {
        object: hidden,
        source,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    for face_down in [true, false] {
        let mut attempt = game.clone();
        if face_down {
            apply_both(&mut attempt, caster, disguise.clone());
            assert_eq!(
                attempt.observe(caster).face_down_spells[0].underlying,
                Some(physical)
            );
        } else {
            apply_both(
                &mut attempt,
                caster,
                Action::AttemptHiddenLinkedPlay { source, marker },
            );
            assert_eq!(
                attempt.state.pending,
                Pending::RevealedLinkedPlay {
                    player: caster,
                    source,
                    object: hidden
                }
            );
            apply_both(&mut attempt, caster, face_up.clone());
        }
        assert_eq!(attempt.observe(caster).face_down_exile_links, [other_pile]);
        act(&mut attempt, sacrifice.clone());
        assert_eq!(attempt.actor(), Some(original));
        apply_both(&mut attempt, original, silence_elf.clone());
        assert_eq!(
            attempt.state.pending,
            Pending::ManaRollback { player: caster }
        );
        let receipt = attempt.observe(caster).mana_rollback.unwrap();
        assert!(receipt.can_keep && receipt.can_reverse);
        assert!(attempt.observe(original).mana_rollback.is_none());

        let saved = attempt.snapshot();
        for keep in [true, false] {
            let mut answer = attempt.clone();
            answer.restore(&saved).unwrap();
            apply_both(&mut answer, caster, Action::ChooseManaRollback { keep });
            assert_eq!(answer.state.pending, Pending::Priority);
            assert_eq!(answer.actor(), Some(caster));
            assert!(answer.state.stack.is_empty());
            assert!(answer.observe(caster).face_down_spells.is_empty());
            assert_eq!(answer.object_ref(savior), hidden);
            assert_eq!(answer.object_view(savior).zone, Zone::Exile);
            assert_eq!(answer.linked_exile_for_origin(source, None), [hidden]);
            assert_eq!(
                answer.linked_exile_for_origin(other_pile.source, None),
                [sibling]
            );
            for viewer in [original, caster] {
                let view = answer.observe(viewer);
                assert_eq!(view.face_down_exile_links, piles);
                assert_eq!(
                    view.objects
                        .iter()
                        .any(|object| object.reference == hidden && object.card == physical),
                    viewer == original || !face_down
                );
                assert_eq!(
                    view.objects
                        .iter()
                        .any(|object| object.reference == sibling),
                    viewer == original
                );
            }
            if keep {
                assert_eq!(
                    answer.state.players[caster.index()].mana,
                    [0, 2, 0, 0, 0, 0]
                );
                assert_eq!(answer.object_view(prison).zone, Zone::Graveyard);
                assert_eq!(
                    answer.object_view(witness).attached_to,
                    Some(answer.object_ref(elf))
                );
            } else {
                assert_eq!(answer.state.players[caster.index()].mana, floating);
                assert!(answer.on_battlefield(prison));
                assert_eq!(answer.object_view(witness).zone, Zone::Exile);
                // Retrying after tapping the Elf first can fund the spell despite the same foreign choice.
                act(
                    &mut answer,
                    if face_down {
                        disguise.clone()
                    } else {
                        face_up.clone()
                    },
                );
                act(&mut answer, Action::TapMana { card: elf });
                act(&mut answer, sacrifice.clone());
                assert_eq!(answer.actor(), Some(original));
                act(&mut answer, silence_elf.clone());
                pay(&mut answer);
                settle(&mut answer);
                if face_down {
                    assert_eq!(
                        answer.observe(caster).face_down_permanents[0].underlying,
                        Some(physical)
                    );
                } else {
                    assert!(answer.on_battlefield(savior));
                    assert_eq!(answer.object_view(savior).card, physical);
                }
                assert_eq!(answer.observe(caster).face_down_exile_links, [other_pile]);
                assert!(answer.linked_exile_for_origin(source, None).is_empty());
            }
        }
    }
}

#[test]
fn conditional_exile_cast_uses_the_current_turn_and_exact_incarnation_without_authorizing_lands() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &MONK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let grant = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let second = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, second, None);
    settle(&mut game);
    game.move_object(grant, Zone::Exile);
    game.finish_cleanup();
    main_phase(&mut game, player);
    game.state.players[player.index()].mana = [8; 6];
    reject(&mut game, Action::AnnounceExile { card });
    let other = put(&mut game, player, "Hill Giant", Zone::Hand);
    cast(&mut game, other, None);
    settle(&mut game);
    reject(&mut game, Action::PlayLand { card: land });
    let mut blink = game.clone();
    blink.move_object(card, Zone::Hand);
    blink.move_object(card, Zone::Exile);
    reject(&mut blink, Action::AnnounceExile { card });
    act(&mut game, Action::AnnounceExile { card });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
}

#[test]
fn optional_return_uses_one_blocked_attacker_event_and_follows_only_that_incarnation() {
    const RETURN: CardRules = CardRules {
        effect: Effect::Creature(3, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayIfEventPermanentOnBattlefield { skip: 1 },
                Instruction::ReturnEventPermanentToHand,
            ],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::from_name("Bear Cub").unwrap(), &RETURN)]);
    let p = Player::P1;
    let mut game = scenario(p);
    put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let stolen = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), p, None);
    game.state.objects[stolen as usize].summoning_sick = false;
    let blockers = [
        put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield),
        put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield),
    ];
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: stolen });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for blocker in blockers {
        act(
            &mut game,
            Action::Block {
                blocker,
                attacker: stolen,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());
    let mut stale = game.clone();
    stale.move_object(stolen, Zone::Exile);
    stale.move_object(stolen, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(stolen).zone, Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(stolen).zone, Zone::Hand);
    assert_eq!(game.object_view(stolen).owner, p.other());
}
