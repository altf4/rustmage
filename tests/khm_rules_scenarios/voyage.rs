use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TRAVELER: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceOnBattlefield { skip: 1 },
            Instruction::ExileSourceWithLandfallReturn(CounterKind::Voyage),
        ],
    }],
    ..CardRules::EMPTY
};
const LANDS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(6969),
            amount: 2,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::CreatureWithCounter(
            CounterKind::PlusOne,
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    ..CardRules::EMPTY
};

const VEHICLE_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Vehicle"]),
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::DamagedPlayer,
                amount: AmountValue::DamageEventAmount,
            },
            Instruction::GrantExiledResultLandPlayWhileExiled,
        ],
    }],
    ..CardRules::EMPTY
};

fn reach(game: &mut Game, stop: impl Fn(&Game) -> bool) {
    for _ in 0..72 {
        if stop(game) {
            return;
        }
        match game.state.pending {
            Pending::Priority => act(game, Action::Pass),
            Pending::Attackers => act(game, Action::FinishAttackers),
            Pending::Blockers => act(game, Action::FinishBlockers),
            Pending::OrderTriggers { .. } => {
                choose(game, |a| matches!(a, Action::PutTrigger { .. }))
            }
            Pending::Damage => {
                let range = game.damage_assignment_range().unwrap();
                act(
                    game,
                    Action::AssignDamage {
                        target: range.target,
                        amount: range.maximum,
                    },
                );
            }
            _ => panic!("unexpected pending choice {:?}", game.state.pending),
        }
    }
    panic!("expected turn boundary");
}

#[test]
fn each_vehicle_combat_hit_grants_only_land_faces_and_only_at_ordinary_land_timing() {
    let rules =
        fixture_rules::activate(&[(Card::from_name("Short Bow").unwrap(), &VEHICLE_OBSERVER)]);
    rules.pair_faces(Card::Divination, Card::from_name("Tranquil Cove").unwrap());
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let observer = put(&mut game, p, "Short Bow", Zone::Battlefield);
    let walker = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let mut vehicles = vec![];
    for _ in 0..2 {
        let rider = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let bike = put(&mut game, p, "High-Speed Hoverbike", Zone::Battlefield);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: bike,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let object = game.object_ref(rider);
        act(&mut game, Action::ChooseCrewer { object });
        act(&mut game, Action::FinishCrew);
        if game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::PayCosts { .. }))
        {
            pay(&mut game);
        }
        settle(&mut game);
        assert_eq!(stats(&game, bike), (2, 2));
        vehicles.push(bike);
    }
    let spell = put(&mut game, q, "Shock", Zone::Library);
    let modal = put(&mut game, q, "Divination", Zone::Library);
    let land = put(&mut game, q, "Forest", Zone::Library);
    let stale = put(&mut game, q, "Island", Zone::Library);
    reach(&mut game, |g| g.state.pending == Pending::Attackers);
    for attacker in [vehicles[0], vehicles[1], walker] {
        act(&mut game, Action::Attack { card: attacker });
    }
    act(&mut game, Action::FinishAttackers);
    reach(&mut game, |g| {
        g.state.stack.len() == 2 && g.state.pending == Pending::Priority
    });
    assert_eq!(game.state.players[q.index()].life, 14);
    for hit in &game.state.stack {
        assert_eq!(hit.source.unwrap().id, observer);
        assert_eq!(hit.damage_event.as_ref().unwrap().amount, 2);
    }
    pair(&mut game);
    assert_eq!(game.object_view(stale).zone, Zone::Exile);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.object_view(modal).zone, Zone::Library);
    game.move_object(observer, Zone::Graveyard);
    pair(&mut game);
    for card in [stale, land, modal, spell] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    assert_eq!(game.observe(q).exile_permissions.len(), 3);
    assert!(
        game.observe(q)
            .exile_permissions
            .iter()
            .all(|permission| permission.land_only && permission.player == p)
    );
    reject(&mut game, Action::PlayLandBack { card: modal });
    let old = game.object_ref(stale);
    game.move_object(stale, Zone::Hand);
    game.move_object(stale, Zone::Exile);
    assert_ne!(old, game.object_ref(stale));
    reach(&mut game, |g| {
        g.state.step == Step::Main2 && g.state.pending == Pending::Priority && g.actor() == Some(p)
    });
    game.state.players[p.index()].mana = [8; 6];
    for card in [spell, modal] {
        reject(&mut game, Action::AnnounceExile { card });
    }
    reject(&mut game, Action::PlayLand { card: stale });
    assert!(
        game.legal_actions()
            .contains(&Action::PlayLandBack { card: modal })
    );
    replay(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).controller, p);
    reject(&mut game, Action::PlayLandBack { card: modal });
    let turn = game.state.turn;
    reach(&mut game, |g| {
        g.state.turn > turn
            && g.state.active == p
            && g.state.step == Step::Main1
            && g.state.pending == Pending::Priority
            && g.actor() == Some(p)
    });
    replay(&mut game, Action::PlayLandBack { card: modal });
    assert_eq!(game.object_view(modal).zone, Zone::Battlefield);
    assert_eq!(game.object_view(modal).controller, p);
    assert_ne!(game.object_view(modal).kinds & 2, 0);
}

#[track_caller]
fn replay(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap_or_else(|| {
            panic!(
                "missing {action:?} for {:?} in {:?}: {:?}",
                game.actor(),
                game.state.pending,
                game.legal_actions()
            )
        });
    indexed
        .apply_index(game.actor().unwrap(), indexed.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

fn pair(game: &mut Game) {
    act(game, Action::Pass);
    replay(game, Action::Pass);
}

fn order(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

fn upkeep(game: &mut Game) {
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
}

fn exile_traveler(game: &mut Game) {
    upkeep(game);
    pair(game);
    replay(game, Action::ChooseOptional { accept: true });
}

fn lands(game: &mut Game, controller: Player) {
    if game.actor() != Some(controller) {
        act(game, Action::Pass);
    }
    let spell = put(game, controller, "Opt", Zone::Hand);
    cast(game, spell, None);
    pair(game);
    order(game);
}

#[test]
fn voyage_counters_are_public_and_returns_apply_entry_counters_before_drawing() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TRAVELER),
        (Card::from_name("Opt").unwrap(), &LANDS),
        (Card::from_name("Short Bow").unwrap(), &OBSERVER),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let traveler = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, p, "Short Bow", Zone::Battlefield);
        let mut declined = game.clone();
        upkeep(&mut declined);
        pair(&mut declined);
        replay(&mut declined, Action::ChooseOptional { accept: false });
        assert_eq!(declined.object_view(traveler).zone, Zone::Battlefield);
        assert!(declined.observe(p).exile_landfall_returns.is_none());
        exile_traveler(&mut game);
        let exiled = game.object_ref(traveler);
        for viewer in [p, p.other()] {
            let view = game.observe(viewer);
            let grants = view.exile_landfall_returns.unwrap();
            assert_eq!(grants.len(), 1);
            assert_eq!(grants[0].object, exiled);
            assert_eq!(grants[0].counter, CounterKind::Voyage);
        }
        lands(&mut game, p);
        assert_eq!(game.state.stack.len(), 2);
        assert_ne!(
            game.state.stack[0].entering_object,
            game.state.stack[1].entering_object
        );
        for count in 1..=2 {
            pair(&mut game);
            replay(&mut game, Action::ChooseOptional { accept: true });
            assert_eq!(game.counter_count(traveler, CounterKind::Voyage), count);
            assert_eq!(game.object_ref(traveler), exiled);
        }
        lands(&mut game, p);
        let library_before = game.state.players[p.index()].library.len();
        pair(&mut game);
        replay(&mut game, Action::ChooseOptional { accept: false });
        assert_eq!(
            game.state.players[p.index()].library.len(),
            library_before - 2
        );
        assert_eq!(game.object_view(traveler).zone, Zone::Battlefield);
        assert_eq!(game.counter_count(traveler, CounterKind::PlusOne), 2);
        assert_eq!(game.counter_count(traveler, CounterKind::Voyage), 0);
        assert!(game.observe(p).exile_landfall_returns.is_none());
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 21);
        assert_eq!(
            game.state.players[p.index()].library.len(),
            library_before - 2
        );
    }
}

#[test]
fn only_the_exiled_cards_owner_gets_land_triggers_and_a_zero_counter_return_is_legal() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TRAVELER),
        (Card::from_name("Opt").unwrap(), &LANDS),
    ]);
    let owner = Player::P0;
    let thief = owner.other();
    let mut game = scenario(thief);
    let traveler = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let confiscate = put(&mut game, thief, "Confiscate", Zone::Hand);
    cast(&mut game, confiscate, Some(Target::Card(traveler)));
    settle(&mut game);
    assert_eq!(game.object_view(traveler).controller, thief);
    exile_traveler(&mut game);
    lands(&mut game, thief);
    assert!(game.state.stack.is_empty());
    lands(&mut game, owner);
    assert!(game.state.stack.iter().all(|item| item.controller == owner));
    let before = game.state.players[owner.index()].library.len();
    pair(&mut game);
    replay(&mut game, Action::ChooseOptional { accept: false });
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].library.len(), before);
    assert_eq!(game.object_view(traveler).controller, owner);
    assert_eq!(game.counter_count(traveler, CounterKind::PlusOne), 0);
}

#[test]
fn countering_one_land_trigger_and_reexiling_the_card_cannot_rebind_the_other() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TRAVELER),
        (Card::from_name("Opt").unwrap(), &LANDS),
        (Card::from_name("Negate").unwrap(), &COUNTER),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let traveler = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    exile_traveler(&mut game);
    lands(&mut game, p);
    let first = game.object_ref(traveler);
    let trigger = game.state.stack.last().unwrap().id;
    let counter = put(&mut game, p, "Negate", Zone::Hand);
    cast(&mut game, counter, Some(Target::Stack(trigger)));
    pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.counter_count(traveler, CounterKind::Voyage), 0);
    game.move_object(traveler, Zone::Battlefield);
    exile_traveler(&mut game);
    assert_ne!(game.object_ref(traveler), first);
    assert_eq!(game.state.stack.len(), 1);
    pair(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.counter_count(traveler, CounterKind::Voyage), 0);
    assert_eq!(game.object_view(traveler).zone, Zone::Exile);
}

const SNOW_GRAVE: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Object {
        zone: TargetZone::Graveyard,
        kinds: 1 | 2 | 16 | 32 | 64 | 128,
        relation: 0,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    },
    predicate: &TargetPredicate::Snow,
};
const STAFF: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(SNOW_GRAVE),
        program: &[Instruction::GrantTargetedGraveyardPlayTapped],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};
const SNOW_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SNOW_LAND: CardRules = CardRules {
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const INDEPENDENT_CAST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantCreatureGraveyardCastThisTurn {
            entry_counter: None,
            additional_types: &[],
        }],
    ),
    ..CardRules::EMPTY
};
const INDEPENDENT_LANDS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLandFromGraveyard],
    }],
    ..CardRules::EMPTY
};

fn activate_staff(game: &mut Game, staff: CardId, physical: CardId, invalid: &[CardId]) {
    act(
        game,
        Action::AnnounceActivate {
            card: staff,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for &card in invalid {
        reject(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(physical),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn grave_cast(game: &Game, id: CardId, permission: u64) -> Action {
    Action::AnnounceGraveyardPaid {
        object: game.object_ref(id),
        permission,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn a_snow_graveyard_cast_keeps_its_mana_cost_and_only_its_chosen_route_enters_tapped() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Short Bow").unwrap(), &STAFF),
        (Card::GrizzlyBears, &SNOW_CREATURE),
        (Card::from_name("Opt").unwrap(), &INDEPENDENT_CAST),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let staff = put(&mut game, p, "Short Bow", Zone::Battlefield);
    let card = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let foreign = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    let nonsnow = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let alternative = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, alternative, None);
    settle(&mut game);
    activate_staff(&mut game, staff, card, &[foreign, nonsnow]);
    assert!(game.object_view(staff).tapped);
    game.move_object(staff, Zone::Graveyard);
    settle(&mut game);
    let permissions = game.observe(p).paid_graveyard_cast_permissions;
    assert_eq!(permissions.len(), 2);
    let tapped = permissions.iter().find(|r| r.play_tapped).unwrap();
    let ordinary = permissions.iter().find(|r| !r.play_tapped).unwrap();
    assert_eq!(tapped.exact_card, Some(game.object_ref(card)));
    for (grant, expected) in [(ordinary.id, false), (tapped.id, true)] {
        let mut branch = game.clone();
        let action = grave_cast(&branch, card, grant);
        branch.state.players[p.index()].mana = [0; 6];
        reject(&mut branch, action.clone());
        branch.state.players[p.index()].mana = [0, 0, 0, 0, 2, 0];
        replay(&mut branch, action);
        pay(&mut branch);
        let payment = branch.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(payment.origin, Zone::Graveyard);
        assert_eq!(payment.permission_enters_tapped, expected);
        assert!(!payment.exile_on_graveyard);
        assert_eq!(payment.payment, [0, 0, 0, 0, 2, 0]);
        let mut countered = branch.clone();
        act(&mut countered, Action::Pass);
        let counter = put(&mut countered, p.other(), "Counterspell", Zone::Hand);
        cast(&mut countered, counter, Some(Target::Spell(card)));
        settle(&mut countered);
        assert_eq!(countered.object_view(card).zone, Zone::Graveyard);
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Battlefield);
        assert_eq!(branch.object_view(card).tapped, expected);
    }
}

#[test]
fn a_snow_land_play_tracks_timing_quota_exact_incarnation_and_its_independent_untapped_route() {
    let rules = fixture_rules::activate(&[
        (Card::from_name("Short Bow").unwrap(), &STAFF),
        (Card::Forest, &SNOW_LAND),
        (Card::from_name("Spare Dagger").unwrap(), &INDEPENDENT_LANDS),
        (Card::GrizzlyBears, &SNOW_CREATURE),
    ]);
    rules.pair_faces(Card::GrizzlyBears, Card::from_name("Island").unwrap());
    let p = Player::P0;
    let mut game = scenario(p);
    let staff = put(&mut game, p, "Short Bow", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    put(&mut game, p, "Spare Dagger", Zone::Battlefield);
    activate_staff(&mut game, staff, land, &[]);
    settle(&mut game);
    let grant = game.observe(p).paid_graveyard_cast_permissions[0];
    let granted = Action::PlayGrantedGraveyardLand {
        object: game.object_ref(land),
        permission: grant.id,
        face: CastFace::Normal,
    };
    let mut ordinary = game.clone();
    replay(&mut ordinary, Action::PlayLand { card: land });
    assert!(!ordinary.object_view(land).tapped);
    let mut stale = game.clone();
    stale.move_object(land, Zone::Hand);
    stale.move_object(land, Zone::Graveyard);
    reject(&mut stale, granted.clone());
    let mut capped = game.clone();
    let other = put(&mut capped, p, "Mountain", Zone::Hand);
    replay(&mut capped, Action::PlayLand { card: other });
    reject(&mut capped, granted.clone());
    let mut prohibited = game.clone();
    let jailer = put(
        &mut prohibited,
        p.other(),
        "Soulless Jailer",
        Zone::Battlefield,
    );
    assert!(!prohibited.legal_actions().contains(&granted));
    reject(&mut prohibited, granted.clone());
    assert_eq!(prohibited.object_view(land).zone, Zone::Graveyard);
    assert!(!prohibited.state.land_played);
    assert_eq!(
        prohibited.observe(p).paid_graveyard_cast_permissions[0],
        grant
    );
    prohibited.move_object(jailer, Zone::Graveyard);
    replay(&mut prohibited, granted.clone());
    assert!(prohibited.object_view(land).tapped);
    let mut expired = game.clone();
    let turn = expired.state.turn;
    expired.begin_step(Step::End);
    reach(&mut expired, |g| {
        g.state.turn > turn && g.state.active == p && g.state.step == Step::Main1
    });
    assert!(
        expired
            .observe(p)
            .paid_graveyard_cast_permissions
            .is_empty()
    );
    reject(&mut expired, granted.clone());
    replay(&mut game, granted);
    assert!(game.object_view(land).tapped);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(game.observe(p).paid_graveyard_cast_permissions.is_empty());

    let mut modal = scenario(p);
    let staff = put(&mut modal, p, "Short Bow", Zone::Battlefield);
    let front = put(&mut modal, p, "Grizzly Bears", Zone::Graveyard);
    activate_staff(&mut modal, staff, front, &[]);
    settle(&mut modal);
    let grant = modal.observe(p).paid_graveyard_cast_permissions[0];
    let back = Action::PlayGrantedGraveyardLand {
        object: modal.object_ref(front),
        permission: grant.id,
        face: CastFace::Back,
    };
    replay(&mut modal, back);
    assert_eq!(modal.object_view(front).card.name(), "Island");
    assert!(modal.object_view(front).tapped);
}
