//! Exact self-departure return grants on dying and exiled creatures.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::BattlefieldDeparture(
            DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[Zone::Graveyard, Zone::Exile],
                ..DepartureRule::ANY
            },
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnEventCardToHand],
    }],
    ..CardRules::EMPTY
};
const EXILE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Exile]),
    ..CardRules::EMPTY
};

fn grant(game: &mut Game, caster: Player, creature: CardId) {
    let spell = spawn(game, caster, Card::LightningBolt, Zone::Hand);
    cast(game, spell, Some(Target::Card(creature)));
    settle(game);
}

#[test]
fn a_granted_return_checks_the_actual_destination_and_exact_new_object() {
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &GRANT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    game.record_fixed_control_batch([(game.object_ref(creature), p)]);
    grant(&mut game, p, creature);
    for zone in [Zone::Exile, Zone::Graveyard] {
        let mut branch = game.clone();
        branch.move_object(creature, zone);
        assert_eq!(branch.state.pending_triggers.len(), 1);
        let trigger = &branch.state.pending_triggers[0];
        assert_eq!(trigger.controller, p);
        let link = trigger.return_link.as_ref().unwrap();
        assert_eq!(link.object, branch.object_ref(creature));
        assert_eq!(link.zone, zone);
        branch.prepare_triggers();
        let mut stale = branch.clone();
        stale.move_object(creature, Zone::Hand);
        stale.move_object(creature, zone);
        settle(&mut stale);
        assert_eq!(stale.object_view(creature).zone, zone);
        settle(&mut branch);
        assert_eq!(branch.object_view(creature).zone, Zone::Hand);
        assert_eq!(branch.object_view(creature).owner, p.other());
    }
    let mut bounced = game.clone();
    bounced.move_object(creature, Zone::Hand);
    assert!(bounced.state.pending_triggers.is_empty());
    game.finish_cleanup();
    game.move_object(creature, Zone::Exile);
    assert!(game.state.pending_triggers.is_empty());
}

fn meld_pair(p: Player) -> (Game, CardId, CardId) {
    let mut game = scenario(p);
    let source = spawn(
        &mut game,
        p,
        Card::from_catalogue_id(4846),
        Zone::Battlefield,
    );
    let partner = spawn(
        &mut game,
        p,
        Card::from_catalogue_id(1443),
        Zone::Battlefield,
    );
    game.state.step = Step::Draw;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    game.state.players[p.index()].mana = [8; 6];
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    choose(&mut game, |a| matches!(a, Action::PayResolutionMana { .. }));
    let object = game.object_ref(partner);
    act(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    assert_eq!(game.object_view(source).card, Card::from_catalogue_id(3344));
    (game, source, partner)
}

#[test]
fn exiled_meld_components_share_one_granted_return_and_each_moves_independently() {
    let removal = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(Card::LightningBolt, &GRANT), (removal, &EXILE)]);
    let p = Player::P1;
    let (mut game, source, partner) = meld_pair(p);
    grant(&mut game, p, source);
    let exile = spawn(&mut game, p, removal, Zone::Hand);
    cast(&mut game, exile, Some(Target::Card(source)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    choose(&mut game, |a| matches!(a, Action::ChooseMeldOrder { .. }));
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(
        trigger
            .return_link
            .as_ref()
            .unwrap()
            .additional_returning
            .as_ref()
            .unwrap()
            .len(),
        1
    );
    let saved = game.snapshot();
    let mut stale = game.clone();
    stale.move_object(partner, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Hand);
    assert_eq!(stale.object_view(partner).zone, Zone::Graveyard);
    stale.restore(&saved).unwrap();
    settle(&mut stale);
    for id in [source, partner] {
        assert_eq!(stale.object_view(id).zone, Zone::Hand);
    }
}

const RECOMMISSION: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 17,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 3,
        }),
        &[Instruction::ReturnToBattlefieldWithCounterIfKinds {
            kind: CounterKind::PlusOne,
            kinds: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 17,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn a_return_counter_uses_the_prospective_entrant_after_the_copy_replacement() {
    let _rules = fixture_rules::activate(&[
        (Card::LightningBolt, &RECOMMISSION),
        (Card::GrizzlyBears, &COPY),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let artifact = put(&mut game, p, "Cultivator's Caravan", Zone::Battlefield);
    let creature = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let target = spawn(&mut game, p, Card::GrizzlyBears, Zone::Graveyard);
    let spell = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut stale = game.clone();
    stale.move_object(target, Zone::Exile);
    stale.move_object(target, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(target).zone, Zone::Graveyard);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let before = game.snapshot();
    for (selection, expected) in [(Some(artifact), 0), (Some(creature), 1), (None, 1)] {
        let mut direct = game.clone();
        let mut indexed = game.clone();
        let action = Action::ChooseEntryCopy {
            object: selection.map(|id| direct.object_ref(id)),
        };
        let index = direct
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        act(&mut direct, action);
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        assert_eq!(direct.snapshot(), indexed.snapshot());
        settle(&mut direct);
        assert_eq!(direct.object_view(target).zone, Zone::Battlefield);
        assert_eq!(
            direct
                .object_view(target)
                .counters
                .get(CounterKind::PlusOne),
            expected
        );
        indexed.restore(&before).unwrap();
        assert_eq!(indexed.snapshot(), game.snapshot());
    }
}

const EXCAVATE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfTargetHasUnearth { skip: 3 },
            Instruction::ExileTargetsRemember,
            Instruction::ReturnExiledResultToHands,
            Instruction::Skip(1),
            Instruction::ReturnToHand,
        ],
    ),
    ..CardRules::EMPTY
};
const UNEARTH: ActivatedAbility = ActivatedAbility::unearth(ManaCost {
    generic: 1,
    colored: [0; 6],
});
const HAS_UNEARTH: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[UNEARTH],
    ..CardRules::EMPTY
};
const LEND_UNEARTH: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantTargetActivationUntilEndOfTurn(0)],
    ),
    activated: &[UNEARTH],
    ..CardRules::EMPTY
};
const REMOVE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RemovePlayerCreatureAbilities {
            players: PlayerSet::Each,
            duration: AnimationDuration::EndOfTurn,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn printed_unearth_exiles_before_returning_to_hand_while_a_lost_ability_leaves_the_old_replacement()
{
    let removal = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::LightningBolt, &EXCAVATE),
        (Card::HillGiant, &HAS_UNEARTH),
        (removal, &REMOVE),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = spawn(&mut game, p, Card::HillGiant, Zone::Graveyard);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: creature,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(creature).exile_on_exit);
    let bounce = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    let blank = spawn(&mut game, p, removal, Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(creature)));
    let generation = game.object_ref(creature).generation;
    let mut removed = game.clone();
    cast(&mut removed, blank, None);
    settle(&mut removed);
    assert_eq!(removed.object_view(creature).zone, Zone::Exile);
    assert_eq!(removed.object_ref(creature).generation, generation + 1);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.object_ref(creature).generation, generation + 2);

    let ordinary = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    game.record_fixed_control_batch([(game.object_ref(ordinary), p)]);
    let bounce = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(ordinary)));
    settle(&mut game);
    assert_eq!(game.object_view(ordinary).zone, Zone::Hand);
    assert_eq!(game.object_view(ordinary).owner, p.other());
    assert_eq!(game.object_ref(ordinary).generation, 1);
}

#[test]
fn a_melded_permanent_with_granted_unearth_returns_both_exiled_fronts_to_hand() {
    let lend = Card::from_name("Shock").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::LightningBolt, &EXCAVATE), (lend, &LEND_UNEARTH)]);
    let p = Player::P1;
    let (mut game, source, partner) = meld_pair(p);
    let grant = spawn(&mut game, p, lend, Zone::Hand);
    cast(&mut game, grant, Some(Target::Card(source)));
    settle(&mut game);
    let granted = Action::AnnounceSelfGrantedAbility {
        source: game.object_ref(source),
        grant_timestamp: game.state.self_granted_abilities.as_ref().unwrap()[0].timestamp,
        counter_payment: Counters::default(),
    };
    assert!(!game.legal_actions().contains(&granted));
    reject(&mut game, granted);
    let bounce = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(source)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let actions = game.legal_actions();
    let index = actions
        .iter()
        .position(|a| matches!(a, Action::ChooseMeldOrder { .. }))
        .unwrap();
    act(&mut game, actions[index].clone());
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    for id in [source, partner] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    indexed.restore(&saved).unwrap();
    assert!(matches!(
        indexed.state.pending,
        Pending::MeldOrdering { .. }
    ));
}

#[test]
fn excavation_exiles_koh_with_chosen_unearth_even_though_it_cannot_activate_it() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                destinations: &[Zone::Exile],
                kinds: 1,
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let observer = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &HAS_UNEARTH),
        (Card::LightningBolt, &EXCAVATE),
        (observer, &OBSERVER),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let koh = put(&mut game, p, "Koh, the Face Stealer", Zone::Hand);
    let donor = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    cast(&mut game, koh, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(donor),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Exile);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: koh,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let exiled = game.object_ref(donor);
    act(&mut game, Action::ChooseLinkedExile { object: exiled });
    settle(&mut game);
    let activation = Action::AnnounceBorrowedAbility {
        card: koh,
        exiled,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(!game.legal_actions().contains(&activation));
    reject(&mut game, activation);
    spawn(&mut game, p, observer, Zone::Battlefield);
    let bounce = spawn(&mut game, p, Card::LightningBolt, Zone::Hand);
    let generation = game.object_ref(koh).generation;
    let life = game.state.players[p.index()].life;
    cast(&mut game, bounce, Some(Target::Card(koh)));
    settle(&mut game);
    assert_eq!(game.object_ref(koh).generation, generation + 2);
    assert_eq!(game.object_view(koh).zone, Zone::Hand);
    assert_eq!(game.state.players[p.index()].life, life + 1);
}
