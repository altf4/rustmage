//! Exact cast cohorts, normal spell timing and shared one-use allowances.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(5),
                result: LibraryExile::Remember,
            },
            Instruction::GrantRememberedExileSpellAllowance,
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const FORK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::ABILITY)),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};

fn activate(game: &mut Game, source: CardId) -> u64 {
    choose(game, |action| {
        matches!(
            action,
            Action::Activate { card, ability: 0, .. }
                | Action::AnnounceActivate { card, ability: 0, .. }
                if *card == source
        )
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    game.state.stack.last().unwrap().id
}

fn announce(game: &Game, card: CardId, allowance: u64, face: CastFace) -> Action {
    Action::AnnounceExileAllowance {
        object: game.object_ref(card),
        allowance,
        face,
        flash_surcharge: false,
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn paid_exile_allowance_qualifies_selected_faces_and_spends_on_the_committed_cast() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let source_ref = game.object_ref(source);
    let outsider = put(&mut game, player, "Lightning Strike", Zone::Exile);
    let land = put(&mut game, player, "Mountain", Zone::Library);
    let creature = put(&mut game, player, "Bear Cub", Zone::Library);
    let adventure = put(&mut game, player, "Questing Druid", Zone::Library);
    let sorcery = put(&mut game, player, "Divination", Zone::Library);
    let instant = put(&mut game, player, "Lightning Strike", Zone::Library);
    let counter = put(&mut game, enemy, "Cancel", Zone::Hand);
    let resolution = activate(&mut game, source);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    let observation = game.observe(player);
    let [grant] = observation.paid_exile_allowances.as_slice() else {
        panic!("one cast allowance");
    };
    assert_eq!((grant.source, grant.resolution), (source_ref, resolution));
    assert_eq!(grant.objects.len(), 5);
    let id = grant.id;
    for card in [land, creature, adventure, sorcery, instant] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
        assert!(grant.objects.contains(&game.object_ref(card)));
    }
    for invalid in [outsider, land, creature, adventure] {
        let action = announce(&game, invalid, id, CastFace::Normal);
        reject(&mut game, action);
    }
    reject(&mut game, Action::AnnounceExile { card: instant });
    reject(&mut game, Action::PlayLand { card: land });
    let strike = announce(&game, instant, id, CastFace::Normal);
    let draw = announce(&game, sorcery, id, CastFace::Normal);
    let mut inset = game.clone();
    inset.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    let action = announce(&inset, adventure, id, CastFace::Adventure);
    act(&mut inset, action);
    pay(&mut inset);
    assert_eq!(
        inset.state.stack.last().unwrap().cast.unwrap().face,
        CastFace::Adventure
    );
    assert!(inset.observe(player).paid_exile_allowances.is_empty());

    let mut different_incarnation = game.clone();
    different_incarnation.move_object(instant, Zone::Graveyard);
    different_incarnation.move_object(instant, Zone::Exile);
    reject(&mut different_incarnation, strike.clone());
    let fresh = announce(&different_incarnation, instant, id, CastFace::Normal);
    reject(&mut different_incarnation, fresh);

    let mut off_turn = game.clone();
    off_turn.state.active = enemy;
    off_turn.state.step = Step::End;
    assert!(off_turn.legal_actions().contains(&strike));
    reject(&mut off_turn, draw.clone());
    off_turn.state.players[player.index()].mana = [0; 6];
    reject(&mut off_turn, strike.clone());
    assert_eq!(off_turn.observe(player).paid_exile_allowances[0].id, id);

    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 1];
    let mut independent = game.clone();
    let instant_ref = independent.object_ref(instant);
    independent.grant_exile_play_permission(player, instant_ref, false);
    act(&mut independent, Action::AnnounceExile { card: instant });
    act(
        &mut independent,
        Action::ChooseTarget {
            target: Target::Player(enemy),
        },
    );
    pay(&mut independent);
    assert_eq!(independent.observe(player).paid_exile_allowances[0].id, id);

    let mut failed = game.clone();
    let blocker = put(&mut failed, player, "Banishing Light", Zone::Battlefield);
    let prisoner = put(&mut failed, enemy, "Bear Cub", Zone::Exile);
    failed.state.exile_links.push(ExileLink {
        source: failed.object_ref(blocker),
        exiled: failed.object_ref(prisoner),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });
    act(&mut failed, strike.clone());
    assert!(failed.state.cast_rollback.is_some());
    failed.finish_cast_rollback(false);
    assert_eq!(failed.object_view(instant).zone, Zone::Exile);
    assert_eq!(failed.observe(player).paid_exile_allowances[0].id, id);
    assert!(failed.legal_actions().contains(&strike));

    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == strike)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, strike.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.observe(player).announcing_exile_allowance, Some(id));
    assert_eq!(game.observe(enemy).announcing_exile_allowance, Some(id));
    assert_eq!(game.observe(player).paid_exile_allowances[0].id, id);
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.object_view(instant).zone, Zone::Exile);
    assert!(indexed.legal_actions().contains(&strike));

    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(enemy),
        },
    );
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.origin, receipt.method),
        (Zone::Exile, CastMethod::Normal)
    );
    assert_eq!(receipt.payment, [0, 0, 0, 1, 0, 1]);
    assert!(game.observe(player).paid_exile_allowances.is_empty());
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(instant)));
    settle(&mut game);
    assert_eq!(game.object_view(instant).zone, Zone::Graveyard);
    game.state.players[player.index()].mana = [8; 6];
    reject(&mut game, draw);
}

#[test]
fn copied_and_repeated_activations_own_separate_cohorts_and_the_same_turn_boundary() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &GRANT),
        (Card::from_name("Opt").unwrap(), &FORK),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let fork = put(&mut game, player, "Opt", Zone::Hand);
    let mut spells = Vec::new();
    for _ in 0..3 {
        for _ in 0..4 {
            put(&mut game, player, "Forest", Zone::Library);
        }
        spells.push(put(&mut game, player, "Divination", Zone::Library));
    }
    let first = activate(&mut game, source);
    let second = activate(&mut game, source);
    cast(&mut game, fork, Some(Target::Stack(second)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap().id;
    assert!(game.state.stack.last().unwrap().is_copy);
    assert_ne!(second, copy);
    settle(&mut game);

    let view = game.observe(player);
    let cohorts = &view.paid_exile_allowances;
    assert_eq!(cohorts.len(), 3);
    for (grant, (resolution, spell)) in cohorts
        .iter()
        .zip([copy, second, first].into_iter().zip(spells.iter().rev()))
    {
        assert_eq!(grant.resolution, resolution);
        assert_eq!(grant.expiry, ExilePlayExpiry::EndOfNextTurn);
        assert!(grant.objects.contains(&game.object_ref(*spell)));
    }
    let allowed = announce(&game, spells[2], cohorts[0].id, CastFace::Normal);
    let cross = announce(&game, spells[2], cohorts[1].id, CastFace::Normal);
    reject(&mut game, cross);
    act(&mut game, allowed);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.observe(player).paid_exile_allowances.len(), 2);

    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.state.active, player.other());
    assert!(
        game.observe(player)
            .paid_exile_allowances
            .iter()
            .all(|grant| { grant.expiry == ExilePlayExpiry::EndOfNextTurn })
    );
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.state.active, player);
    let next_turn = game.state.turn;
    assert!(
        game.observe(player)
            .paid_exile_allowances
            .iter()
            .all(|grant| { grant.expiry == ExilePlayExpiry::Turn(next_turn) })
    );
    game.state.step = Step::Main1;
    game.state.players[player.index()].mana = [8; 6];
    let in_time = announce(&game, spells[1], cohorts[1].id, CastFace::Normal);
    assert!(game.legal_actions().contains(&in_time));
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert!(game.observe(player).paid_exile_allowances.is_empty());
    assert_eq!(game.object_view(spells[1]).zone, Zone::Exile);
}
