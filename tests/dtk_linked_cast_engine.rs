//! Exact linked exile and self-graveyard casting proofs for Dragons of Tarkir.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const TROVE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        program: &[Instruction::ExileGraveyardLinked(PlayerSet::Targeted)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileWithOneSpellEachTurn],
    }],
    ..CardRules::EMPTY
};

fn linked_spell(game: &Game, source: CardId, spell: CardId) -> Action {
    Action::AnnounceLinkedPaid {
        object: game.object_ref(spell),
        source: game.object_ref(source),
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

fn linked_land(game: &Game, source: CardId, land: CardId) -> Action {
    Action::PlayLinkedPaidLand {
        object: game.object_ref(land),
        source: game.object_ref(source),
        face: CastFace::Normal,
    }
}

fn fork_action(game: &mut Game, action: Action) {
    let original = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap_or_else(|| panic!("missing {action:?}"));
    let mut fork = scenario(P);
    fork.restore(&original).unwrap();
    fork.apply_index(fork.actor().unwrap(), fork.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), original);
    act(game, action);
    assert_eq!(game.snapshot(), fork.snapshot());
}

#[test]
fn a_linked_exile_spell_uses_only_the_selected_troves_quota_and_land_plays_do_not_use_it() {
    let source = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(source, &TROVE)]);
    let mut game = scenario(P);
    let trove = spawn(&mut game, P, source, Zone::Hand);
    let spell = put(&mut game, Q, "Divination", Zone::Graveyard);
    let other = put(&mut game, Q, "Shock", Zone::Graveyard);
    let land = put(&mut game, Q, "Island", Zone::Graveyard);
    let unrelated = put(&mut game, P, "Opt", Zone::Exile);
    let own_grave = put(&mut game, P, "Opt", Zone::Graveyard);

    cast(&mut game, trove, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(own_grave).zone, Zone::Graveyard);
    for id in [spell, other, land] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    let decoy = linked_spell(&game, trove, unrelated);
    reject(&mut game, decoy);
    let naked = Action::AnnounceExile { card: spell };
    reject(&mut game, naked);

    let selection = linked_spell(&game, trove, spell);
    let mut cancelled = game.clone();
    fork_action(&mut cancelled, selection.clone());
    assert!(cancelled.observe(P).source_play_uses.is_empty());
    cancelled.finish_cast_rollback(false);
    assert_eq!(cancelled.object_view(spell).zone, Zone::Exile);
    assert!(cancelled.legal_actions().contains(&selection));

    let mut land_first = game.clone();
    let land_action = linked_land(&land_first, trove, land);
    fork_action(&mut land_first, land_action);
    assert!(land_first.observe(P).source_play_uses.is_empty());
    assert!(land_first.legal_actions().contains(&selection));

    fork_action(&mut game, selection);
    assert!(game.observe(P).source_play_uses.is_empty());
    pay(&mut game);
    settle(&mut game);
    let used = game.observe(P).source_play_uses;
    assert_eq!(used.len(), 1);
    assert_eq!(used[0].source, game.object_ref(trove));
    assert_eq!(used[0].kind, SourcePlayKind::LinkedExileSpellOnce);
    assert_eq!(used[0].player, Some(P));
    let forbidden = linked_spell(&game, trove, other);
    reject(&mut game, forbidden);

    let land_action = linked_land(&game, trove, land);
    fork_action(&mut game, land_action);
    assert_eq!(game.object_view(land).controller, P);
    assert_eq!(game.object_view(land).owner, Q);
    assert_eq!(game.observe(P).source_play_uses, used);

    let mut independent = game.clone();
    independent.grant_exile_play_permission(P, game.object_ref(other), false);
    act(&mut independent, Action::AnnounceExile { card: other });
    act(
        &mut independent,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut independent);
    assert_eq!(independent.observe(P).source_play_uses, used);

    let mut stolen = game.clone();
    stolen.record_control(game.object_ref(trove), Q, None);
    act(&mut stolen, Action::Pass);
    let opposing_player = linked_spell(&stolen, trove, other);
    fork_action(&mut stolen, opposing_player);
    act(
        &mut stolen,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    pay(&mut stolen);
    assert!(
        stolen
            .observe(Q)
            .source_play_uses
            .iter()
            .any(|row| row.source == used[0].source && row.player == Some(Q))
    );

    game.move_object(trove, Zone::Exile);
    let lost_permission = linked_spell(&game, trove, other);
    reject(&mut game, lost_permission);
}

#[test]
fn one_trove_does_not_spend_a_second_troves_spell_use() {
    let source = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(source, &TROVE)]);
    let mut game = scenario(P);
    let one = spawn(&mut game, P, source, Zone::Hand);
    let two = spawn(&mut game, P, source, Zone::Hand);
    let first = put(&mut game, Q, "Divination", Zone::Graveyard);
    for trove in [one, two] {
        cast(&mut game, trove, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        settle(&mut game);
        if trove == one {
            put(&mut game, Q, "Divination", Zone::Graveyard);
        }
    }
    let second = game
        .observe(P)
        .objects
        .iter()
        .find(|row| row.id != first && row.zone == Zone::Exile && row.name == "Divination")
        .unwrap()
        .id;
    let first_action = linked_spell(&game, one, first);
    act(&mut game, first_action);
    pay(&mut game);
    settle(&mut game);
    let wrong_source = linked_spell(&game, one, second);
    reject(&mut game, wrong_source);
    let second_action = linked_spell(&game, two, second);
    fork_action(&mut game, second_action);
    pay(&mut game);
    assert_eq!(game.observe(P).source_play_uses.len(), 2);
}
