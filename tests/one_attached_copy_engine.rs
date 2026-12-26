//! Exact attachment-trigger copies, with ordinary target and token choices.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const COPY_TARGET: TargetRule = TargetRule::Filtered {
    base: &TargetRule::creature_you_control(),
    predicate: &TargetPredicate::OtherThanAttachmentEventRecipient,
};
const HERO: Card = Card(5328);
const BLADE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::JobSelect { token: HERO }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesAttachedToCreature,
            targets: TargetPlan::Single(TargetSpec::one(COPY_TARGET)),
            program: &[
                Instruction::MayIfAttachmentEventLive { skip: 1 },
                Instruction::CopyTargetUntilAttachmentEnds,
            ],
        },
    ],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
        program: &[Instruction::AttachSource],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_priority(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn accept_copy() -> Action {
    Action::ChooseOptional { accept: true }
}

fn equip(game: &mut Game, equipment: CardId, creature: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: equipment,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(game, choose_target(creature));
    pay(game);
    pass_priority(game);
}

#[test]
fn mandatory_token_attachment_targets_another_creature_and_optionally_copies_its_values() {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &BLADE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let donor = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let equipment = put(&mut game, player, "Short Bow", Zone::Hand);
        game.add_counter(donor, CounterKind::PlusOne, 2);
        game.state.objects[donor as usize].tapped = true;
        cast(&mut game, equipment, None);
        pass_priority(&mut game);
        assert_eq!(game.object_view(equipment).attached_to, None);

        let mut absent = game.clone();
        absent.move_object(equipment, Zone::Exile);
        pass_priority(&mut absent);
        assert_eq!(
            absent
                .observe(player)
                .objects
                .iter()
                .filter(|object| object.zone == Zone::Battlefield && object.card == HERO)
                .count(),
            2
        );
        assert!(absent.state.stack.is_empty());

        pass_priority(&mut game);
        let tokens: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::ChooseCreatedToken { object } => Some(object),
                _ => None,
            })
            .collect();
        let &[other_token, wearer] = tokens.as_slice() else {
            panic!("one mandatory recipient chosen from two replacement-created tokens");
        };
        reject(&mut game, Action::ChooseOptional { accept: false });
        act(&mut game, Action::ChooseCreatedToken { object: wearer });
        assert_eq!(game.object_view(equipment).attached_to, Some(wearer));
        reject(&mut game, choose_target(wearer.card));
        reject(&mut game, choose_target(enemy));
        act(&mut game, choose_target(donor));
        game.add_counter(wearer.card, CounterKind::PlusOne, 2);

        let mut lost_donor = game.clone();
        lost_donor.move_object(donor, Zone::Exile);
        pass_priority(&mut lost_donor);
        assert_eq!(lost_donor.state.pending, Pending::Priority);
        assert_eq!(lost_donor.object_view(wearer.card).card, HERO);

        let mut copied_donor = game.clone();
        copied_donor.apply_temporary_copy(
            copied_donor.object_ref(donor),
            CopyRecipe::new(card("Healer's Hawk")),
            CopyDeadline::EndOfTurn,
        );
        pass_priority(&mut copied_donor);
        act(&mut copied_donor, accept_copy());
        copied_donor.expire_temporary_copies(true);
        assert_eq!(copied_donor.object_view(donor).card, Card::HillGiant);
        assert_eq!(
            copied_donor.object_view(wearer.card).card,
            card("Healer's Hawk")
        );

        pass_priority(&mut game);

        let revision = game.revision();
        let saved = game.snapshot();
        let accept = accept_copy();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &accept)
            .unwrap();
        let mut raw = game.clone();
        act(&mut raw, accept);
        game.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), raw.snapshot());
        let copied = game.object_view(wearer.card);
        assert_eq!(copied.card, Card::HillGiant);
        assert!(copied.is_token());
        assert!(!copied.tapped);
        assert_eq!(stats(&game, wearer.card), (5, 5));
        assert_eq!(game.object_view(other_token.card).card, HERO);
        assert_eq!(game.state.objects[donor as usize].zone, Zone::Battlefield);

        raw.restore(&saved).unwrap();
        assert_eq!(
            raw.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );
        act(&mut raw, Action::ChooseOptional { accept: false });
        assert_eq!(raw.object_view(wearer.card).card, HERO);
        assert_eq!(raw.object_view(equipment).attached_to, Some(wearer));

        game.move_object(donor, Zone::Graveyard);
        assert_eq!(game.object_view(wearer.card).card, Card::HillGiant);
        let mut detached = game.clone();
        assert!(detached.unattach(detached.object_ref(equipment)));
        assert_eq!(detached.object_view(wearer.card).card, HERO);
        assert_eq!(detached.counter_count(wearer.card, CounterKind::PlusOne), 2);

        let mut phased = game.clone();
        phased.phase_out_batch(&[equipment]);
        phased.phase_in_for_untap(player);
        assert_eq!(phased.object_view(equipment).attached_to, Some(wearer));
        assert_eq!(phased.object_view(wearer.card).card, HERO);

        let mut departed = game.clone();
        departed.move_object(wearer.card, Zone::Exile);
        departed.state_based_actions();
        assert_eq!(departed.object_view(equipment).attached_to, None);

        game.move_object(equipment, Zone::Exile);
        assert_eq!(game.object_view(wearer.card).card, HERO);
    }
}

#[test]
fn target_exclusion_and_copy_lifetime_use_the_original_attachment_event() {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &BLADE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let id = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let donor = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let equipment = game.object_ref(id);
    let first_ref = game.object_ref(first);
    let second_ref = game.object_ref(second);

    assert!(game.attach_equipment(equipment, first_ref));
    assert!(game.attach_equipment(equipment, second_ref));
    game.prepare_triggers();
    let newest = game
        .state
        .ordering_triggers
        .iter()
        .find(|trigger| {
            trigger
                .attachment_trigger
                .as_ref()
                .is_some_and(|event| event.recipient == second_ref)
        })
        .unwrap()
        .id;
    act(&mut game, Action::PutTrigger { id: newest });
    reject(&mut game, choose_target(second));
    act(&mut game, choose_target(donor));
    reject(&mut game, choose_target(first));
    act(&mut game, choose_target(second));

    // The obsolete event still excluded its original wearer, but cannot ask
    // to copy now even though it had a different legal target.
    pass_priority(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    pass_priority(&mut game);
    act(&mut game, accept_copy());
    assert_eq!(game.object_view(first).card, Card::GrizzlyBears);
    assert_eq!(game.object_view(second).card, Card::HillGiant);

    equip(&mut game, id, first);
    assert_eq!(game.object_view(id).attached_to, Some(first_ref));
    assert_eq!(game.object_view(second).card, Card::GrizzlyBears);
    reject(&mut game, choose_target(first));
    act(&mut game, choose_target(donor));

    let original_event = *game
        .state
        .stack
        .last()
        .unwrap()
        .attachment_trigger
        .as_ref()
        .unwrap()
        .as_ref();
    assert!(game.unattach(equipment));
    assert!(game.attach_equipment(equipment, first_ref));
    assert!(!game.exact_attachment_event_is_live(&original_event));
    game.prepare_triggers();
    act(&mut game, choose_target(second));
    pass_priority(&mut game);
    act(&mut game, Action::ChooseOptional { accept: false });
    pass_priority(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.object_view(first).card, Card::GrizzlyBears);
}

#[test]
fn copying_an_animated_noncreature_makes_the_equipment_detach_and_ends_the_copy() {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &BLADE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let subject = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    game.change_object_form(
        game.object_ref(artifact),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((2, 2)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        characteristic_layers::AnimationTypeMode::AddCreature,
    );
    assert!(game.is_creature(artifact));
    equip(&mut game, equipment, subject);
    act(&mut game, choose_target(artifact));
    pass_priority(&mut game);
    act(&mut game, accept_copy());
    assert_eq!(game.object_view(equipment).attached_to, None);
    assert_eq!(game.object_view(subject).card, Card::GrizzlyBears);
    assert!(game.is_creature(subject));
    assert!(game.temporary_copy_row(game.object_ref(subject)).is_none());
}

#[test]
fn mandatory_created_token_choice_belongs_to_the_equipment_controller() {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &BLADE)]);
    let creator = Player::P0;
    let chooser = creator.other();
    let mut game = scenario(creator);
    put(&mut game, creator, "Doubling Season", Zone::Battlefield);
    let bystander = put(&mut game, creator, "Grizzly Bears", Zone::Battlefield);
    let equipment = put(&mut game, creator, "Short Bow", Zone::Hand);
    cast(&mut game, equipment, None);
    pass_priority(&mut game);
    let exact = game.object_ref(equipment);
    game.change_controller(exact, chooser);
    pass_priority(&mut game);

    assert_eq!(
        game.state.pending,
        Pending::CreatedToken { player: chooser }
    );
    let choices = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseCreatedToken { object } => Some(object),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(choices.len(), 2);
    for candidate in &choices {
        let created = game.object_view(candidate.card);
        assert_eq!(created.card, HERO);
        assert_eq!(created.controller, creator);
    }
    let bystander = game.object_ref(bystander);
    reject(&mut game, Action::ChooseCreatedToken { object: bystander });
    reject(&mut game, Action::ChooseOptional { accept: false });

    let action = Action::ChooseCreatedToken { object: choices[1] };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(chooser, game.revision(), index)
        .unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(equipment).attached_to, Some(choices[1]));
    assert_eq!(game.object_view(equipment).controller, chooser);
}
