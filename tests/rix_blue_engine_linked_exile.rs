use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const HIDDEN_HAND: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            program: &[
                Instruction::ExileTargetHandFaceDownLinked,
                Instruction::DrawScaled(PlayerSet::Targeted, AmountValue::MovedCount),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToHand],
        },
    ],
    ..CardRules::EMPTY
};

fn put_ability_on_stack(game: &mut Game, target: Player) -> CardId {
    let source = put(game, Player::P0, "Grizzly Bears", Zone::Hand);
    cast(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    source
}

#[test]
fn linked_hand_is_hidden_from_both_seats_and_returns_only_from_the_original_source() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HIDDEN_HAND)]);
    let owner = Player::P1;
    let mut game = scenario(Player::P0);
    let known = put(&mut game, owner, "Island", Zone::Hand);
    let private = put(&mut game, owner, "Swamp", Zone::Hand);
    let known_ref = game.object_ref(known);
    game.remember_public_hand(known_ref);
    let source = put_ability_on_stack(&mut game, owner);
    let source_ref = game.object_ref(source);
    settle(&mut game);

    for viewer in [Player::P0, Player::P1] {
        let view = game.observe(viewer);
        assert_eq!(view.face_down_exile_links.len(), 2);
        assert!(
            view.face_down_exile_links
                .iter()
                .all(|row| row.source == source_ref && row.owner == owner)
        );
        assert!(!view.known_hand.contains(&known_ref));
        for id in [known, private] {
            assert_eq!(game.object_view(id).zone, Zone::Exile);
            assert!(!game.can_view_hideaway(viewer, game.object_ref(id)));
        }
    }
    assert_eq!(game.hand_count(owner), 2);
    let mut bounced = game.clone();
    bounced.move_object(source, Zone::Hand);
    bounced.prepare_triggers();
    settle(&mut bounced);
    assert_eq!(bounced.object_view(known).zone, Zone::Exile);

    game.move_object(source, Zone::Graveyard);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(known).zone, Zone::Hand);
    assert_eq!(game.object_view(private).zone, Zone::Hand);
    assert_eq!(game.hand_count(owner), 4);
    assert!(game.observe(owner.other()).face_down_exile_links.is_empty());
    assert!(
        !game
            .observe(owner.other())
            .known_hand
            .contains(&game.object_ref(known))
    );
}

#[test]
fn source_departure_before_its_enter_trigger_cannot_return_the_later_pile() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HIDDEN_HAND)]);
    let owner = Player::P1;
    let mut game = scenario(Player::P0);
    let exiled = put(&mut game, owner, "Island", Zone::Hand);
    let source = put_ability_on_stack(&mut game, owner);
    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(exiled).zone, Zone::Exile);

    game.move_object(source, Zone::Battlefield);
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Player::P0),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    game.move_object(source, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(exiled).zone, Zone::Exile);
}

const FREE_CAST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::ExileTargetsFreeCastForOwnersWhileExiled],
    ),
    ..CardRules::EMPTY
};

#[test]
fn actual_exile_offers_only_the_owners_free_cast_of_that_incarnation() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &FREE_CAST)]);
    let owner = Player::P0;
    let caster = owner.other();
    let mut game = scenario(owner);
    let permanent = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[permanent as usize].controller = caster;
    let spell = spawn(&mut game, caster, opt, Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Card(permanent)));
    settle(&mut game);

    let exact = game.object_ref(permanent);
    assert_eq!(game.object_view(permanent).zone, Zone::Exile);
    assert!(!game.has_exile_free_permission(caster, permanent));
    assert!(game.has_exile_free_permission(owner, permanent));
    let free_cast = |action: &Action| matches!(action, Action::AnnounceFreeWithOrigin { object, .. } if *object == exact);

    let mut off_turn = game.clone();
    off_turn.state.active = caster;
    assert!(!off_turn.legal_actions().iter().any(free_cast));

    let mut stale = game.clone();
    stale.move_object(permanent, Zone::Graveyard);
    stale.move_object(permanent, Zone::Exile);
    assert!(!stale.has_exile_free_permission(owner, permanent));

    game.state.players[owner.index()].mana = [0; 6];
    choose(&mut game, free_cast);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(permanent).zone, Zone::Battlefield);
    assert_eq!(game.object_view(permanent).controller, owner);
    assert_eq!(game.state.players[owner.index()].mana, [0; 6]);
}

const fn link_activation(targets: TargetPlan, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets,
        program,
        sorcery: false,
        once_per_turn: false,
    }
}
const TARGET_CREATURE: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Creature));
const TWO_LINKS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        link_activation(
            TARGET_CREATURE,
            &[
                Instruction::ExileTargetsLinkedToAbility(0),
                Instruction::IfAbilityLinkedExileCountAtLeast {
                    link: 0,
                    minimum: 2,
                    skip: 1,
                },
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
        ),
        link_activation(
            TARGET_CREATURE,
            &[Instruction::ExileTargetsLinkedToAbility(1)],
        ),
        link_activation(
            TargetPlan::NONE,
            &[Instruction::ChooseAbilityLinkedCreatureReturn(0)],
        ),
    ],
    ..CardRules::EMPTY
};

fn activate_link(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
    }
    pay(game);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn printed_exile_pairs_on_the_same_permanent_keep_distinct_thresholds_and_choices() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &TWO_LINKS)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, opt, Zone::Battlefield);
    let unrelated = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, other, "Serra Angel", Zone::Battlefield);
    let life = game.state.players[player.index()].life;
    activate_link(&mut game, source, 1, Some(Target::Card(unrelated)));
    activate_link(&mut game, source, 0, Some(Target::Card(first)));
    assert_eq!(game.state.players[player.index()].life, life);
    activate_link(&mut game, source, 0, Some(Target::Card(second)));
    assert_eq!(game.state.players[player.index()].life, life + 1);
    assert_eq!(game.observe(other).ability_exile_links.len(), 3);

    activate_link(&mut game, source, 2, None);
    reject(
        &mut game,
        Action::ChooseLinkedExile {
            object: game.object_ref(unrelated),
        },
    );
    let action = Action::ChooseLinkedExile {
        object: game.object_ref(second),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_eq!(game.object_view(second).controller, player);
    assert_eq!(game.object_view(unrelated).zone, Zone::Exile);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
}
