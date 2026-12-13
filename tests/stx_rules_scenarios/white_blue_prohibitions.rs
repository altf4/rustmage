use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{CardName, cards::*, engine::*};

const NAME: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseCardName { nonland: true },
            Instruction::ProhibitOpponentsCastingChosenNameUntilNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};
const LOCK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::PreventTargetAttackAndBlockUntilNextTurn,
            Instruction::PreventTargetActivationsUntilNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};
const OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastFilteredHandFree(CastFilter::Any)],
    ),
    ..CardRules::EMPTY
};

fn cast_in_priority(game: &mut Game, player: Player, spell: CardId, target: Option<Target>) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    cast(game, spell, target);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn name_choice(name: &str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
    }
}

#[test]
fn naming_a_back_face_applies_to_the_opponents_chosen_face_and_immediate_hand_casts() {
    let offering = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &NAME), (offering, &OFFER)]);
    let active = Player::P1;
    let chooser = active.other();
    let mut game = scenario(active);
    let spell = spawn(&mut game, chooser, Card::Shock, Zone::Hand);
    cast_in_priority(&mut game, chooser, spell, None);
    let mdl = Card::from_name("Gwen Stacy").unwrap();
    let back = mdl.back_face().unwrap().name();
    reject(&mut game, name_choice("Forest"));
    let action = name_choice(back);
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed
        .apply_index(chooser, indexed.revision(), index)
        .unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    for viewer in [active, chooser] {
        assert_eq!(
            game.observe(viewer).prohibited_opponent_cast_names,
            [(chooser, CardName::from_name(back).unwrap())]
        );
    }
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, name_choice(mdl.name()));
    let alternative = spawn(&mut indexed, active, mdl, Zone::Hand);
    reject(&mut indexed, Action::AnnounceCast { card: alternative });
    act(&mut indexed, Action::AnnounceBack { card: alternative });
    pay(&mut indexed);
    assert_eq!(
        indexed
            .state
            .stack
            .last()
            .unwrap()
            .source
            .unwrap()
            .card
            .name(),
        back
    );

    let own = spawn(&mut game, active, mdl, Zone::Hand);
    reject(&mut game, Action::AnnounceBack { card: own });
    let mut ordinary = game.clone();
    act(&mut ordinary, Action::AnnounceCast { card: own });
    pay(&mut ordinary);
    assert_eq!(
        ordinary.state.stack.last().unwrap().source.unwrap().card,
        mdl
    );
    for caster in [active, chooser] {
        let mut offered = game.clone();
        let target = if caster == active {
            own
        } else {
            spawn(&mut offered, caster, mdl, Zone::Hand)
        };
        let offer = spawn(&mut offered, caster, offering, Zone::Hand);
        cast_in_priority(&mut offered, caster, offer, None);
        let proposed = Action::CastFreeDuringResolution {
            object: offered.object_ref(target),
            face: CastFace::Back,
        };
        if caster == active {
            reject(&mut offered, proposed);
            assert!(
                offered
                    .legal_actions()
                    .contains(&Action::CastFreeDuringResolution {
                        object: offered.object_ref(target),
                        face: CastFace::Normal
                    })
            );
        } else {
            act(&mut offered, proposed);
            pay(&mut offered);
            assert_eq!(
                offered
                    .state
                    .stack
                    .last()
                    .unwrap()
                    .source
                    .unwrap()
                    .card
                    .name(),
                back
            );
        }
    }
    until(&mut game, |g| {
        g.state.active == chooser && g.state.pending == Pending::Priority
    });
    assert!(
        game.observe(active)
            .prohibited_opponent_cast_names
            .is_empty()
    );
}

#[test]
fn naming_a_disguise_creature_leaves_the_nameless_cast_legal_and_hidden() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &NAME)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p.other(), Card::Shock, Zone::Hand);
    let physical = put(&mut game, p, "Bubble Smuggler", Zone::Hand);
    cast_in_priority(&mut game, p.other(), spell, None);
    act(&mut game, name_choice("Bubble Smuggler"));
    reject(&mut game, Action::AnnounceCast { card: physical });
    announce_hand_disguise(&mut game, physical);
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().card.name(),
        ""
    );
    assert!(
        game.observe(p.other()).face_down_spells[0]
            .underlying
            .is_none()
    );
    assert!(game.observe(p).face_down_spells[0].underlying.is_some());
}

fn until(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if ready(game) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("turn or combat step did not arrive");
}

#[test]
fn a_locked_mana_creature_cannot_attack_or_fund_a_spell_and_recovers_on_the_casters_next_turn() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &LOCK)]);
    let p = Player::P1;
    let caster = p.other();
    let mut game = scenario(p);
    let elf = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let castable = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let spell = spawn(&mut game, caster, Card::Shock, Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    let tap = Action::TapMana { card: elf };
    assert!(game.legal_actions().contains(&tap));
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: castable })
    );
    cast_in_priority(&mut game, caster, spell, Some(Target::Card(elf)));
    reject(&mut game, tap.clone());
    reject(&mut game, Action::AnnounceCast { card: castable });
    let mut defending = game.clone();
    defending.record_control(defending.object_ref(elf), caster, None);
    let attacker = spawn(&mut defending, p, Card::HillGiant, Zone::Battlefield);
    until(&mut defending, |g| g.state.pending == Pending::Attackers);
    act(&mut defending, Action::Attack { card: attacker });
    act(&mut defending, Action::FinishAttackers);
    until(&mut defending, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut defending,
        Action::Block {
            blocker: elf,
            attacker,
        },
    );
    until(&mut game, |g| g.state.pending == Pending::Attackers);
    reject(&mut game, Action::Attack { card: elf });
    until(&mut game, |g| {
        g.state.active == caster && g.state.pending == Pending::Priority
    });
    act(&mut game, Action::Pass);
    act(&mut game, tap);
    assert!(game.object_view(elf).tapped);
}

#[test]
fn control_change_keeps_the_lock_while_blinking_the_artifact_releases_its_new_mana_ability() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &LOCK)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let artifact = put(&mut game, p, "Buried Treasure", Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    let mana = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ActivateMana { card, .. } if *card == artifact))
        .unwrap();
    cast_in_priority(&mut game, p, spell, Some(Target::Card(artifact)));
    reject(&mut game, mana.clone());
    let mut stolen = game.clone();
    stolen.record_control(stolen.object_ref(artifact), p.other(), None);
    act(&mut stolen, Action::Pass);
    reject(&mut stolen, mana.clone());
    let blink = put(&mut game, p, "Scrollshift", Zone::Hand);
    let old = game.object_ref(artifact);
    cast_in_priority(&mut game, p, blink, Some(Target::Card(artifact)));
    assert_ne!(game.object_ref(artifact), old);
    act(&mut game, mana);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
}
