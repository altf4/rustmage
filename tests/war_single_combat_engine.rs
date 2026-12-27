//! Per-seat survivor choices and the independent spell restriction across turns.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const KINDS: u16 = 1 | PLANESWALKER_KIND;
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SacrificePermanentsExceptEachPlayersChoice(KINDS),
            Instruction::ProhibitSpellKindsUntilEndOfNextTurn(KINDS),
        ],
    ),
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDiesBatch {
            filter: CreatureFilter {
                relation: -1,
                other: false,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const PROTECTION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentCausedDiscardAndSacrificeProhibited],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, player: Player, name: &str) -> CardId {
    let id = put(game, player, name, Zone::Battlefield);
    game.add_counter(id, CounterKind::Loyalty, 3);
    id
}

fn select(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

fn resolve_sweep(game: &mut Game, caster: Player) {
    if game.semantic_actor() != Some(caster) {
        act(game, Action::Pass);
    }
    let spell = put(game, caster, "Opt", Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn main_at(game: &mut Game, turn: u32) {
    for _ in 0..64 {
        if game.state.turn == turn
            && game.state.step == Step::Main1
            && game.state.pending == Pending::Priority
        {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("did not reach main phase of turn {turn}");
}

#[test]
fn active_player_chooses_first_and_the_unchosen_creatures_and_walkers_leave_together() {
    let observer = named("Phyrexian Arena");
    let _rules = fixture_rules::activate(&[(named("Opt"), &SWEEP), (observer, &OBSERVER)]);
    for active in [Player::P0, Player::P1] {
        let caster = active.other();
        let mut game = scenario(active);
        spawn(&mut game, active, observer, Zone::Battlefield);
        let keep_active = walker(&mut game, active, "Vivien, Arkbow Ranger");
        let dual = walker(&mut game, active, "Ajani, Caller of the Pride");
        let dual_object = game.object_ref(dual);
        game.change_object_form(
            dual_object,
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: Some((4, 4)),
                keywords: Keywords::INDESTRUCTIBLE,
                duration: AnimationDuration::EndOfTurn,
            },
            characteristic_layers::AnimationTypeMode::AddCreature,
        );
        assert_eq!(game.current_kinds(dual) & KINDS, KINDS);
        let borrowed = put(&mut game, caster, "Grizzly Bears", Zone::Battlefield);
        game.record_control(game.object_ref(borrowed), active, None);
        let keep_caster = walker(&mut game, caster, "Vivien, Arkbow Ranger");
        let caster_creature = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
        resolve_sweep(&mut game, caster);
        assert_eq!(game.semantic_actor(), Some(active));
        assert!(game.legal_actions().contains(&select(&game, borrowed)));
        let other = select(&game, keep_caster);
        reject(&mut game, other);
        let first = select(&game, keep_active);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == first)
            .unwrap();
        let before = game.snapshot();
        act(&mut game, first);
        let raw = game.snapshot();
        game.restore(&before).unwrap();
        game.apply_index(active, game.revision(), index).unwrap();
        assert!(game.snapshot() == raw);
        assert_eq!(game.semantic_actor(), Some(caster));
        assert_eq!(
            game.observe(caster).effect_choice.unwrap().selected[active.index()],
            vec![game.object_ref(keep_active)]
        );
        for card in [dual, borrowed, caster_creature] {
            assert!(game.on_battlefield(card));
        }
        let wrong_owner = select(&game, borrowed);
        reject(&mut game, wrong_owner);
        let second = select(&game, keep_caster);
        act(&mut game, second);
        assert!(game.on_battlefield(keep_active));
        assert!(game.on_battlefield(keep_caster));
        for card in [dual, borrowed, caster_creature] {
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        let view = game.observe(active);
        assert_eq!(
            view.players[active.index()].permanents_sacrificed_this_turn,
            2
        );
        assert_eq!(
            view.players[caster.index()].permanents_sacrificed_this_turn,
            1
        );
        assert_eq!(
            game.state.stack.len(),
            1,
            "only one simultaneous death batch"
        );
        assert_eq!(game.prohibited_spell_kinds(Player::P0), KINDS);
    }
}

#[test]
fn a_protected_player_still_chooses_and_sacrifices_no_permanents_to_the_opposing_effect() {
    let provider = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(named("Opt"), &SWEEP), (provider, &PROTECTION)]);
    let caster = Player::P0;
    let protected = caster.other();
    let mut game = scenario(caster);
    let keeper = put(&mut game, protected, "Bear Cub", Zone::Battlefield);
    let source = spawn(&mut game, protected, provider, Zone::Battlefield);
    let protected_walker = walker(&mut game, protected, "Vivien, Arkbow Ranger");
    resolve_sweep(&mut game, caster);
    assert_eq!(game.semantic_actor(), Some(protected));
    let keep = select(&game, keeper);
    act(&mut game, keep);
    for card in [source, keeper, protected_walker] {
        assert!(game.on_battlefield(card));
    }
    assert_eq!(game.prohibited_spell_kinds(Player::P0), KINDS);
}

fn observe_ban(game: &Game, caster: Player, before_next_turn: u16, this_turn: u16) {
    for viewer in [Player::P0, Player::P1] {
        let view = serde_json::to_value(game.observe(viewer)).unwrap();
        for player in [caster, caster.other()] {
            let grants = &view["players"][player.index()]["turn_cast_grants"];
            let (expected_pending, expected_current) = if player == caster {
                (before_next_turn, this_turn)
            } else {
                (0, 0)
            };
            assert_eq!(
                grants["spell_kinds_prohibited_until_end_of_next_turn"]
                    .as_u64()
                    .unwrap_or_default(),
                u64::from(expected_pending)
            );
            assert_eq!(
                grants["spell_kinds_prohibited_this_turn"]
                    .as_u64()
                    .unwrap_or_default(),
                u64::from(expected_current)
            );
        }
    }
}

#[test]
fn spell_ban_uses_the_chosen_face_and_lasts_through_the_next_actual_turn_cleanup() {
    let _rules = fixture_rules::activate(&[(named("Opt"), &SWEEP)]);
    let active = Player::P0;
    let caster = active.other();
    let mut game = scenario(active);
    let creature = put(&mut game, active, "Bear Cub", Zone::Hand);
    let planeswalker = put(&mut game, active, "Ajani, Caller of the Pride", Zone::Hand);
    let adventure = put(&mut game, active, "Bonecrusher Giant", Zone::Hand);
    let opposing_creature = put(&mut game, caster, "Grizzly Bears", Zone::Hand);
    let opposing_walker = put(&mut game, caster, "Vivien, Arkbow Ranger", Zone::Hand);
    resolve_sweep(&mut game, caster);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.semantic_actor(), Some(active));
    observe_ban(&game, caster, KINDS, 0);
    for card in [creature, planeswalker, adventure] {
        reject(&mut game, Action::AnnounceCast { card });
    }
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceAdventure { card: adventure })
    );
    let shock = put(&mut game, active, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(caster)));
    settle(&mut game);
    assert_eq!(game.prohibited_spell_kinds(Player::P0), KINDS);

    let starting_turn = game.state.turn;
    game.state.turn_skips = Some(Box::new([0, 1]));
    main_at(&mut game, starting_turn + 1);
    assert_eq!(
        game.state.active, active,
        "the origin controller’s next scheduled turn was skipped"
    );
    observe_ban(&game, caster, KINDS, 0);
    game.state.players[active.index()].mana = [8; 6];
    reject(&mut game, Action::AnnounceCast { card: creature });

    main_at(&mut game, starting_turn + 2);
    assert_eq!(game.state.active, caster);
    observe_ban(&game, caster, 0, KINDS);
    game.state.players[caster.index()].mana = [8; 6];
    assert_eq!(game.prohibited_spell_kinds(Player::P0), KINDS);
    for card in [opposing_creature, opposing_walker] {
        reject(&mut game, Action::AnnounceCast { card });
    }
    let during = game.snapshot();
    main_at(&mut game, starting_turn + 3);
    assert_eq!(game.state.active, active);
    game.state.players[active.index()].mana = [8; 6];
    assert_eq!(game.prohibited_spell_kinds(Player::P0), 0);
    observe_ban(&game, caster, 0, 0);
    for card in [creature, planeswalker, adventure] {
        assert!(
            game.legal_actions()
                .contains(&Action::AnnounceCast { card })
        );
    }
    game.restore(&during).unwrap();
    observe_ban(&game, caster, 0, KINDS);
    reject(
        &mut game,
        Action::AnnounceCast {
            card: opposing_creature,
        },
    );
}
