use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OTHER: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1 | 64,
    relation: 1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const FRONT: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(OTHER),
        program: &[Instruction::ReturnDepartedSourceTransformedAttachedToTargetPermanent],
    }],
    ..CardRules::EMPTY
};
const BACK: CardRules = CardRules {
    effect: Effect::Aura(one(OTHER)),
    aura: Some(AuraSpec {
        kinds: 1 | 64,
        relation: 1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    ..CardRules::EMPTY
};
#[test]
fn dying_creature_returns_as_an_aura_on_the_exact_opposing_permanent_under_the_trigger_controllers_control()
 {
    let front = Card::HillGiant;
    let back = Card::from_name("Blanchwood Armor").unwrap();
    let rules = fixture_rules::activate(&[(front, &FRONT), (back, &BACK)]);
    rules.pair_faces(front, back);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p.other(), front, Zone::Battlefield);
    g.record_control(g.object_ref(source), p, None);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    let mut stale = g.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
    let mut changed = g.clone();
    changed.record_control(changed.object_ref(opposing), p, None);
    settle(&mut changed);
    assert_eq!(changed.object_view(source).zone, Zone::Graveyard);
    settle(&mut g);
    let result = g.object_view(source);
    assert_eq!(
        (result.zone, result.card, result.controller, result.owner),
        (Zone::Battlefield, back, p, p.other())
    );
    assert_eq!(result.attached_to, Some(g.object_ref(opposing)));
}

const TAX: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RememberAttachedController { skip: 2 },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::EventPlayer,
                amount: 1,
                optional_skip: None,
                filter: SacrificeFilter {
                    kinds: 0,
                    nonland: true,
                    other: false,
                    source_only: false,
                    subtype: None,
                    tokens: None,
                    keywords: Keywords::NONE,
                    artifact_enchantment_or_token: false,
                },
            },
            Instruction::LoseLife(PlayerSet::EventPlayer, 1),
        ],
    }],
    ..BACK
};

fn tax_fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[(Card::from_name("Blanchwood Armor").unwrap(), &TAX)])
}

fn tax_game(p: Player) -> (Game, CardId, CardId) {
    let mut game = scenario(p);
    let bearer = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, p, "Blanchwood Armor", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    (game, aura, bearer)
}

fn resolve_to_sacrifice(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn attached_controller_is_chosen_at_resolution_and_kept_through_the_bearers_sacrifice() {
    let _rules = tax_fixture();
    for p in [Player::P0, Player::P1] {
        let (mut g, aura, bearer) = tax_game(p);
        let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let island = put(&mut g, p.other(), "Island", Zone::Battlefield);
        let mut stolen = g.clone();
        stolen.record_control(stolen.object_ref(bearer), p, None);
        stolen.state_based_actions();
        assert_eq!(stolen.object_view(aura).zone, Zone::Graveyard);
        resolve_to_sacrifice(&mut stolen);
        assert_eq!(stolen.actor(), Some(p));
        let object = stolen.object_ref(own);
        act(&mut stolen, Action::Sacrifice { object });
        settle(&mut stolen);
        assert_eq!(stolen.state.players[p.index()].life, 19);
        assert_eq!(stolen.state.players[p.other().index()].life, 20);

        resolve_to_sacrifice(&mut g);
        assert_eq!(g.actor(), Some(p.other()));
        let wrong = g.object_ref(island);
        reject(&mut g, Action::Sacrifice { object: wrong });
        let object = g.object_ref(bearer);
        let choice = Action::Sacrifice { object };
        let before = g.snapshot();
        let mut branch = g.clone();
        let index = branch
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        branch
            .apply_index(p.other(), branch.revision(), index)
            .unwrap();
        act(&mut g, choice.clone());
        assert_eq!(g.snapshot(), branch.snapshot());
        g.restore(&before).unwrap();
        act(&mut g, choice);
        settle(&mut g);
        assert_eq!(g.object_view(bearer).zone, Zone::Graveyard);
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.other().index()].life, 19);
    }
}

#[test]
fn reattached_and_departed_auras_identify_the_exact_bearer_through_concurrent_departures() {
    let _rules = tax_fixture();
    let p = Player::P1;
    let (mut g, aura, old) = tax_game(p);
    let next = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let reference = g.object_ref(next);
    assert!(g.battlefield_aura_can_enchant(aura, reference));
    g.commit_equipment_attachment(g.object_ref(aura), reference, true);
    g.move_object(aura, Zone::Hand);
    g.record_control(reference, p, None);
    let mut departed = g.clone();
    departed.move_object(next, Zone::Graveyard);
    departed.move_object(next, Zone::Battlefield);
    assert_eq!(departed.object_view(next).controller, p.other());
    for branch in [&mut g, &mut departed] {
        resolve_to_sacrifice(branch);
        assert_eq!(branch.actor(), Some(p));
        let stale = branch.object_ref(old);
        reject(branch, Action::Sacrifice { object: stale });
        let object = branch.object_ref(own);
        act(branch, Action::Sacrifice { object });
        settle(branch);
        assert_eq!(branch.state.players[p.index()].life, 19);
        assert_eq!(branch.state.players[p.other().index()].life, 20);
    }
    let (mut simultaneous, aura, bearer) = tax_game(p);
    simultaneous.record_control(simultaneous.object_ref(bearer), p, None);
    let before = simultaneous.death_trigger_sources();
    let batch = simultaneous.move_objects_raw(&[bearer, aura], Zone::Graveyard);
    simultaneous.finish_zone_events(&batch, &before);
    settle(&mut simultaneous);
    assert_eq!(simultaneous.state.players[p.index()].life, 19);
    assert_eq!(simultaneous.state.players[p.other().index()].life, 20);
}

#[test]
fn phasing_retains_the_attachment_and_controller_until_a_later_live_or_departure_value() {
    let _rules = tax_fixture();
    let p = Player::P0;
    let (mut g, aura, first) = tax_game(p);
    let second = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let bearer = g.object_ref(second);
    assert!(g.battlefield_aura_can_enchant(aura, bearer));
    g.commit_equipment_attachment(g.object_ref(aura), bearer, true);
    // Spectral Adversary phases its target and any attached Auras together.
    g.phase_out_batch(&[second]);
    assert_eq!(
        (g.object_view(aura).zone, g.object_view(second).zone),
        (Zone::PhasedOut, Zone::PhasedOut)
    );
    let mut returned = g.clone();
    resolve_to_sacrifice(&mut g);
    let victim = g.object_ref(first);
    act(&mut g, Action::Sacrifice { object: victim });
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 19);

    returned.phase_in_for_untap(p.other());
    assert_eq!(returned.object_ref(second), bearer);
    assert_eq!(returned.object_view(aura).attached_to, Some(bearer));
    returned.record_control(bearer, p, None);
    let mut departed = returned.clone();
    departed.move_object(second, Zone::Graveyard);
    departed.move_object(second, Zone::Battlefield);
    for game in [&mut returned, &mut departed] {
        game.state_based_actions();
        resolve_to_sacrifice(game);
        assert_eq!(game.actor(), Some(p));
        let victim = game.object_ref(own);
        act(game, Action::Sacrifice { object: victim });
        settle(game);
        assert_eq!(
            (
                game.state.players[p.index()].life,
                game.state.players[p.other().index()].life
            ),
            (19, 20)
        );
    }
}
