//! Command-zone origin permission with ordinary casting and land-play rules.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EMBLEM: Card = Card::from_catalogue_id(5338);
const EMBLEM_RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EmblemPlayPermanentFromGraveyard],
    }],
    ..CardRules::EMPTY
};

#[test]
fn command_emblems_stack_real_ward_and_keep_the_stat_bonus_through_ability_removal() {
    const KNIGHT_EMBLEM: CardRules = CardRules {
        effect: Effect::Emblem,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::CreatureGroupBonus {
                    filters: &[CreatureFilter {
                        subtype: Some("Knight"),
                        ..CreatureFilter::YOURS
                    }],
                    stats: Stats {
                        power: 1,
                        toughness: 0,
                    },
                },
                StaticAbilityFragment::ControlledPermanentWard {
                    filter: ControlledPermanentFilter {
                        subtype: Some("Knight"),
                        ..ControlledPermanentFilter::ANY
                    },
                    other: false,
                    ability: 0,
                },
            ],
        }],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay::<1>(
                CounterSubject::Related,
            )],
        }],
        ..CardRules::EMPTY
    };
    const PERMANENT: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
        0,
        TargetRelation::Any,
    )));
    const PROBE: CardRules = CardRules {
        effect: Effect::Spell(PERMANENT, &[Instruction::gain_life(1)]),
        ..CardRules::EMPTY
    };
    const REMOVE: CardRules = CardRules {
        effect: Effect::Spell(
            PERMANENT,
            &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (EMBLEM, &KNIGHT_EMBLEM),
        (Card::from_name("Opt").unwrap(), &PROBE),
        (Card::from_name("Unsummon").unwrap(), &REMOVE),
    ]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let knight = put(&mut game, defender, "Knight of Grace", Zone::Battlefield);
    let kindred = put(&mut game, defender, "Firdoch Core", Zone::Battlefield);
    let bear = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut game, attacker, "Knight of Grace", Zone::Battlefield);
    assert!(game.has_subtype(kindred, "Knight"));
    assert!(!game.object_view(kindred).is_creature());
    let emblems = [(); 2].map(|()| {
        let id = game.state.objects.len() as CardId;
        game.create_emblem(defender, EMBLEM);
        assert_eq!(game.object_view(id).zone, Zone::Command);
        game.object_ref(id)
    });
    assert_eq!(
        game.stats(knight),
        Stats {
            power: 4,
            toughness: 2
        }
    );
    assert_eq!(game.stats(bear).power, 2);
    assert_eq!(game.stats(opposing).power, 2);

    let cast_probe = |branch: &mut Game, player, target| {
        let spell = put(branch, player, "Opt", Zone::Hand);
        cast(branch, spell, Some(Target::Card(target)));
        spell
    };
    let pass_pair = |branch: &mut Game| {
        act(branch, Action::Pass);
        act(branch, Action::Pass);
    };
    for (target, caster) in [(bear, attacker), (opposing, defender)] {
        let mut branch = game.clone();
        if caster != attacker {
            act(&mut branch, Action::Pass);
        }
        cast_probe(&mut branch, caster, target);
        assert!(branch.state.ordering_triggers.is_empty());
        assert_eq!(branch.state.stack.len(), 1);
    }

    let mut blanked = game.clone();
    act(&mut blanked, Action::Pass);
    let strip = put(&mut blanked, defender, "Unsummon", Zone::Hand);
    cast(&mut blanked, strip, Some(Target::Card(knight)));
    settle(&mut blanked);
    assert_eq!(
        blanked.stats(knight),
        Stats {
            power: 4,
            toughness: 2
        }
    );
    let mut restored_ward = blanked.clone();
    cast_probe(&mut blanked, attacker, knight);
    assert!(blanked.state.ordering_triggers.is_empty());
    assert_eq!(blanked.state.stack.len(), 1);
    let newest = restored_ward.state.objects.len() as CardId;
    restored_ward.create_emblem(defender, EMBLEM);
    cast_probe(&mut restored_ward, attacker, knight);
    assert!(restored_ward.state.ordering_triggers.is_empty());
    assert_eq!(restored_ward.state.stack.len(), 2);
    assert_eq!(
        restored_ward
            .state
            .stack
            .last()
            .unwrap()
            .attachment_trigger
            .as_ref()
            .unwrap()
            .grantor,
        restored_ward.object_ref(newest),
    );

    let spell = cast_probe(&mut game, attacker, kindred);
    assert_eq!(game.state.ordering_triggers.len(), 2);
    for (item, grantor) in game.state.ordering_triggers.iter().zip(emblems) {
        assert_eq!(item.controller, defender);
        assert_eq!(item.source.unwrap().object, game.object_ref(kindred));
        assert_eq!(item.attachment_trigger.as_ref().unwrap().grantor, grantor);
    }
    let action = Action::PutTrigger {
        id: game.state.ordering_triggers[0].id,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|row| *row == action)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(defender, game.revision(), index)
        .unwrap();
    act(&mut game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    let mana = game.state.players[attacker.index()]
        .mana
        .iter()
        .sum::<u32>();
    let pay_one = Action::PayResolutionMana {
        payment: [0, 0, 0, 0, 0, 1],
    };
    for _ in 0..2 {
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(attacker));
        assert_eq!(
            game.observe(attacker)
                .resolution_payment
                .unwrap()
                .cost
                .generic,
            1
        );
        act(&mut game, pay_one.clone());
    }
    assert_eq!(
        game.state.players[attacker.index()]
            .mana
            .iter()
            .sum::<u32>(),
        mana - 2
    );
    settle(&mut game);
    assert_eq!(game.state.players[attacker.index()].life, 21);

    pass_pair(&mut indexed);
    act(&mut indexed, pay_one);
    pass_pair(&mut indexed);
    act(&mut indexed, Action::DeclineResolutionMana);
    assert_eq!(indexed.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(indexed.state.players[attacker.index()].life, 20);
}

#[test]
fn command_emblem_requires_graveyard_ownership_and_ordinary_costs() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &EMBLEM_RULES)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let first = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    let another_land = put(&mut game, player, "Island", Zone::Graveyard);
    let sorcery = put(&mut game, player, "Divination", Zone::Graveyard);
    let other_creature = put(&mut game, opponent, "Bear Cub", Zone::Graveyard);
    let other_land = put(&mut game, opponent, "Forest", Zone::Graveyard);
    for card in [other_creature, other_land] {
        game.state.objects[card as usize].controller = player;
    }
    game.create_emblem(opponent, EMBLEM);
    reject(&mut game, Action::AnnounceCast { card: first });
    reject(&mut game, Action::PlayLand { card: land });

    let emblem = game.state.objects.len() as CardId;
    game.create_emblem(player, EMBLEM);
    let mut displaced = game.clone();
    displaced.state.objects[emblem as usize].zone = Zone::Exile;
    reject(&mut displaced, Action::AnnounceCast { card: first });
    reject(&mut displaced, Action::PlayLand { card: land });
    assert_eq!(game.object_view(emblem).zone, Zone::Command);
    reject(
        &mut game,
        Action::AnnounceCast {
            card: other_creature,
        },
    );
    reject(&mut game, Action::PlayLand { card: other_land });
    reject(&mut game, Action::AnnounceCast { card: sorcery });

    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, Action::AnnounceCast { card: first });
    let play_land = Action::PlayLand { card: land };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == play_land)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, play_land.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, play_land);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    reject(&mut game, Action::PlayLand { card: another_land });
    reject(&mut game, Action::AnnounceCast { card: first });

    game.state.players[player.index()].mana = [0, 0, 0, 0, 4, 0];
    for card in [first, second] {
        act(&mut game, Action::AnnounceCast { card });
        pay(&mut game);
        let receipt = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(
            (receipt.caster, receipt.origin, receipt.method),
            (player, Zone::Graveyard, CastMethod::Normal),
        );
        assert_eq!(receipt.payment.iter().sum::<u32>(), 2);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn command_emblem_filters_the_selected_face_and_preserves_flash_timing() {
    let _rules = fixture_rules::activate(&[(EMBLEM, &EMBLEM_RULES)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.create_emblem(player, EMBLEM);
    let sailor = put(&mut game, player, "Spectral Sailor", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    let adventure = put(&mut game, player, "Questing Druid", Zone::Graveyard);
    let modal = put(&mut game, player, "Gwen Stacy", Zone::Graveyard);
    let transforming = put(&mut game, player, "Esper Origins", Zone::Graveyard);
    assert!(game.has_graveyard_cast_face(player, adventure, CastFace::Normal));
    assert!(!game.has_graveyard_cast_face(player, adventure, CastFace::Adventure));
    assert!(!game.has_graveyard_cast_face(player, transforming, CastFace::Normal));
    assert!(game.has_graveyard_cast_face(player, transforming, CastFace::Back));
    reject(&mut game, Action::AnnounceAdventure { card: adventure });
    reject(&mut game, Action::AnnounceCast { card: transforming });
    reject(&mut game, Action::AnnounceBack { card: transforming });

    let mut flash_window = game.clone();
    flash_window.state.active = opponent;
    flash_window.state.step = Step::End;
    reject(&mut flash_window, Action::PlayLand { card: land });
    reject(&mut flash_window, Action::AnnounceCast { card: adventure });
    act(&mut flash_window, Action::AnnounceCast { card: sailor });
    pay(&mut flash_window);
    settle(&mut flash_window);
    assert_eq!(flash_window.object_view(sailor).zone, Zone::Battlefield);

    let back = game.object_view(modal).card.back_face().unwrap();
    act(&mut game, Action::AnnounceBack { card: modal });
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.origin, receipt.method, receipt.face),
        (Zone::Graveyard, CastMethod::Normal, CastFace::Back)
    );
    assert_eq!(receipt.payment.iter().sum::<u32>(), 5);
    settle(&mut game);
    assert_eq!(game.object_view(modal).card, back);
    assert_eq!(game.object_view(modal).zone, Zone::Battlefield);
}

const OPPONENT_EMBLEM: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const GIVE_EMBLEM: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateEmblems {
            players: PlayerSet::Opponent,
            factory: EMBLEM,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opponent_owned_emblems_each_damage_their_controller_at_upkeep() {
    let _rules = fixture_rules::activate(&[
        (EMBLEM, &OPPONENT_EMBLEM),
        (Card::from_name("Opt").unwrap(), &GIVE_EMBLEM),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        for _ in 0..2 {
            let spell = put(&mut game, player, "Opt", Zone::Hand);
            cast(&mut game, spell, None);
            settle(&mut game);
        }
        let emblems = game
            .state
            .objects
            .iter()
            .filter(|object| object.card == EMBLEM && object.zone == Zone::Command)
            .collect::<Vec<_>>();
        assert_eq!(emblems.len(), 2);
        assert!(
            emblems
                .iter()
                .all(|emblem| emblem.owner == opponent && emblem.controller == opponent)
        );

        game.state.step = Step::End;
        for _ in 0..12 {
            if game.state.players[opponent.index()].life == 18 {
                break;
            }
            choose(&mut game, |action| {
                matches!(action, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(game.state.active, opponent);
        assert_eq!(game.state.step, Step::Upkeep);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(game.state.players[opponent.index()].life, 18);
    }
}

#[test]
fn command_emblem_returns_each_exact_dead_card_under_its_control_at_the_next_end_step() {
    const DEATH_EMBLEM: CardRules = CardRules {
        effect: Effect::Emblem,
        triggers: &[
            TriggeredAbility::on_departure(
                DepartureRule::CREATURE_DIES,
                &[Instruction::ScheduleNextEndStepWithDeathCards { ability: 1 }],
            ),
            TriggeredAbility::untargeted(
                TriggerCondition::DelayedTargetEvent,
                &[Instruction::ReturnDelayedGraveyardObjectsUnderControl],
            ),
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(EMBLEM, &DEATH_EMBLEM)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    game.begin_step(Step::End);
    game.create_emblem(player, EMBLEM);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let stolen = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let stale = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.destroy_objects_outcome([own, stolen, stale].map(|id| game.object_ref(id)));
    game.prepare_triggers();
    let put_trigger_or_pass =
        |action: &Action| matches!(action, Action::Pass | Action::PutTrigger { .. });
    for _ in 0..12 {
        if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
            break;
        }
        choose(&mut game, put_trigger_or_pass);
    }
    assert_eq!(game.state.step, Step::End);
    for id in [own, stolen, stale] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    game.move_object(stale, Zone::Exile);
    game.move_object(stale, Zone::Graveyard);
    let stale_ref = game.object_ref(stale);
    game.begin_step(Step::End);
    game.prepare_triggers();
    let snapshot = game.snapshot();
    let action = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::PutTrigger { .. }))
        .unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    let resolve_returns = |game: &mut Game| {
        for _ in 0..12 {
            if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
                return;
            }
            choose(game, put_trigger_or_pass);
        }
        panic!("delayed return fixture did not finish");
    };
    resolve_returns(&mut game);
    resolve_returns(&mut indexed);
    assert_eq!(indexed.snapshot(), game.snapshot());
    for (id, owner) in [(own, player), (stolen, opponent)] {
        let returned = game.object_view(id);
        assert_eq!(
            (returned.zone, returned.controller, returned.owner),
            (Zone::Battlefield, player, owner)
        );
    }
    assert_eq!(game.object_ref(stale), stale_ref);
    assert_eq!(game.object_view(stale).zone, Zone::Graveyard);
    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, action);
    resolve_returns(&mut indexed);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

#[test]
fn only_actual_player_damage_recipients_get_the_emblem_after_an_untargeted_batch() {
    const DAMAGE_EMBLEM: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::DamageOpponentsRecordPlayers(AmountValue::Fixed(6)),
                Instruction::CreateEmblems {
                    players: PlayerSet::RecordedDamagePlayers,
                    factory: EMBLEM,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    const REDIRECTION: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(
            TargetRule::YOUR_CREATURE,
        ))),
        aura: Some(AuraSpec::YOUR_CREATURE),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::RedirectControllerDamageToEnchantedCreature,
            )],
        }],
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let redirecting_aura = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[
        (spell, &DAMAGE_EMBLEM),
        (EMBLEM, &OPPONENT_EMBLEM),
        (redirecting_aura, &REDIRECTION),
    ]);
    let caster = Player::P0;
    let recipient = caster.other();
    for (amount, protector) in [(6, None), (0, Some("The Wanderer")), (0, Some("Pacifism"))] {
        let mut game = scenario(caster);
        let redirect = put(&mut game, recipient, "Gigantosaurus", Zone::Battlefield);
        if let Some(name) = protector {
            let object = put(&mut game, recipient, name, Zone::Battlefield);
            if name == "Pacifism" {
                game.state.objects[object as usize].attached_to = Some(game.object_ref(redirect));
            } else {
                game.add_counter(object, CounterKind::Loyalty, 5);
            }
        }
        let spell = put(&mut game, caster, spell.name(), Zone::Hand);
        cast(&mut game, spell, None);
        let saved = game.snapshot();
        let actor = game.actor().unwrap();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(actor, game.revision(), index).unwrap();
        act(&mut game, Action::Pass);
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.players[recipient.index()].life, 20 - amount);
        assert_eq!(
            game.object_view(redirect).damage,
            if protector == Some("Pacifism") { 6 } else { 0 }
        );
        let emblems: Vec<_> = game
            .state
            .objects
            .iter()
            .filter(|object| object.card == EMBLEM && object.zone == Zone::Command)
            .collect();
        assert_eq!(emblems.len(), usize::from(amount > 0));
        if let [emblem] = emblems.as_slice() {
            assert_eq!((emblem.owner, emblem.controller), (recipient, recipient));
        }
        indexed.restore(&saved).unwrap();
        act(&mut indexed, Action::Pass);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
}
