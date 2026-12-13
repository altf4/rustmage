use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};

const TRICKERY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CounterTargetThenMillAndCastDifferentName],
    ),
    ..CardRules::EMPTY
};

const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn replay(game: &mut Game, action: Action) {
    let save = game.snapshot();
    let mut indexed = game.clone();
    let player = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&save).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

fn random_mill(amount: usize) -> Rng {
    (0..)
        .map(Rng)
        .find(|rng| 1 + (*rng).below(3) as usize == amount)
        .unwrap()
}

fn respond(game: &mut Game, player: Player, target: Target) -> CardId {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    let trick = put(game, player, "Opt", Zone::Hand);
    cast(game, trick, Some(target));
    trick
}

fn resolve_one(game: &mut Game) {
    act(game, Action::Pass);
    replay(game, Action::Pass);
}

fn offered(game: &Game, id: CardId, face: CastFace) -> Action {
    Action::CastExiledDuringResolution {
        object: game.object_ref(id),
        face,
    }
}

fn finish_cast(game: &mut Game) {
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        replay(game, Action::FinishResolutionCasts);
    }
}

#[test]
fn targeted_controller_mills_each_random_amount_and_may_cast_only_the_different_nonland() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TRICKERY)]);
    for player in [Player::P0, Player::P1] {
        for amount in 1..=3 {
            let mut game = scenario(player);
            let untouched = game.state.players[player.index()].library.clone();
            let other_library = game.state.players[player.other().index()].library.clone();
            let hit = put(&mut game, player, "Hill Giant", Zone::Library);
            let same = put(&mut game, player, "Grizzly Bears", Zone::Library);
            let land = put(&mut game, player, "Island", Zone::Library);
            let milled: Vec<_> = (0..amount)
                .map(|_| put(&mut game, player, "Mountain", Zone::Library))
                .collect();
            let target = put(&mut game, player, "Grizzly Bears", Zone::Hand);
            cast(&mut game, target, None);
            let caster = player.other();
            let trick = respond(&mut game, caster, Target::Spell(target));
            game.state.players[player.index()].mana = [0; 6];
            let mut expected = random_mill(amount);
            game.state.rng = expected;
            assert_eq!(1 + expected.below(3) as usize, amount);
            resolve_one(&mut game);
            assert_eq!(game.actor(), Some(player));
            assert_eq!(game.object_view(target).zone, Zone::Graveyard);
            assert!(
                milled
                    .iter()
                    .all(|&id| game.object_view(id).zone == Zone::Graveyard)
            );
            assert_eq!(game.state.rng, expected);
            for viewer in [player, caster] {
                let view = game.observe(viewer);
                let prefix = view.cascade.as_ref().unwrap();
                assert_eq!(prefix.controller, player);
                assert_eq!(
                    prefix.exiled.iter().map(|r| r.card).collect::<Vec<_>>(),
                    [land, same, hit]
                );
                assert!(view.last_dice_roll.is_none());
            }
            for wrong in [same, land, target] {
                let action = offered(&game, wrong, CastFace::Normal);
                reject(&mut game, action);
            }
            let action = offered(&game, hit, CastFace::Normal);
            assert_eq!(game.apply(caster, action.clone()), Err(Error::WrongActor));
            let mut declined = game.clone();
            replay(&mut declined, Action::FinishResolutionCasts);
            let mut all = vec![land, same, hit];
            let mut decline_rng = expected;
            decline_rng.shuffle(&mut all);
            all.extend(&untouched);
            assert_eq!(declined.state.players[player.index()].library, all);
            assert_eq!(declined.state.rng, decline_rng);
            assert_eq!(declined.object_view(trick).zone, Zone::Graveyard);
            replay(&mut game, action);
            finish_cast(&mut game);
            let spell = game.state.stack.last().unwrap();
            assert_eq!(spell.controller, player);
            assert_eq!(spell.cast.unwrap().origin, Zone::Exile);
            assert_eq!(spell.cast.unwrap().payment, [0; 6]);
            let mut remaining = vec![land, same];
            expected.shuffle(&mut remaining);
            remaining.extend(&untouched);
            assert_eq!(game.state.players[player.index()].library, remaining);
            assert_eq!(game.state.players[caster.index()].library, other_library);
            assert_eq!(game.state.rng, expected);
            settle(&mut game);
            assert_eq!(game.object_view(hit).zone, Zone::Battlefield);
            assert_eq!(game.object_view(hit).controller, player);
        }
    }
}

#[test]
fn an_uncounterable_spell_still_exiles_and_an_unfundable_hit_returns_with_the_rest() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TRICKERY)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let hit = put(&mut game, p, "Bayou Groff", Zone::Library);
    let same = put(&mut game, p, "Tyrranax Rex", Zone::Library);
    let milled = put(&mut game, p, "Island", Zone::Library);
    let rex = put(&mut game, p, "Tyrranax Rex", Zone::Hand);
    cast(&mut game, rex, None);
    respond(&mut game, p, Target::Spell(rex));
    game.state.players[p.index()].mana = [0; 6];
    game.state.rng = random_mill(1);
    resolve_one(&mut game);
    assert_eq!(game.object_view(rex).zone, Zone::Stack);
    assert_eq!(game.object_view(milled).zone, Zone::Graveyard);
    assert_eq!(game.object_view(same).zone, Zone::Exile);
    let groff = offered(&game, hit, CastFace::Normal);
    reject(&mut game, groff);
    replay(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.object_view(rex).zone, Zone::Battlefield);
    for card in [same, hit] {
        assert!(game.state.players[p.index()].library[..2].contains(&card));
    }
}

#[test]
fn the_exiled_front_may_qualify_even_though_its_cast_back_matches_the_targeted_spell() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TRICKERY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let hit = put(&mut game, p, "Blex, Vexing Pest", Zone::Library);
    put(&mut game, p, "Mountain", Zone::Library);
    let original = put(&mut game, p, "Blex, Vexing Pest", Zone::Hand);
    act(&mut game, Action::AnnounceBack { card: original });
    pay(&mut game);
    respond(&mut game, p.other(), Target::Spell(original));
    game.state.rng = random_mill(1);
    resolve_one(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
    assert!(
        game.legal_actions()
            .contains(&offered(&game, hit, CastFace::Normal))
    );
    let back = offered(&game, hit, CastFace::Back);
    replay(&mut game, back);
    finish_cast(&mut game);
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.source.unwrap().card.name(), "Search for Blex");
    assert_eq!(spell.cast.unwrap().origin, Zone::Exile);
}

#[test]
fn losing_the_only_target_before_resolution_preserves_the_library_and_rng() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TRICKERY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let victim = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, victim, None);
    let trick = respond(&mut game, p.other(), Target::Spell(victim));
    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    let counter = put(&mut game, p, "Counterspell", Zone::Hand);
    cast(&mut game, counter, Some(Target::Spell(victim)));
    resolve_one(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    let rng = game.state.rng;
    let library = game.state.players[p.index()].library.clone();
    resolve_one(&mut game);
    assert_eq!(game.object_view(trick).zone, Zone::Graveyard);
    assert_eq!(game.state.rng, rng);
    assert_eq!(game.state.players[p.index()].library, library);
    assert!(game.observe(p).cascade.is_none());
}

#[test]
fn a_targeted_copy_uses_its_own_controller_and_bottoms_every_exile_when_no_card_qualifies() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &TRICKERY),
        (Card::from_name("Negate").unwrap(), &COPY),
    ]);
    let p = Player::P0;
    let copier = p.other();
    let mut game = scenario(p);
    let original = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, original, None);
    act(&mut game, Action::Pass);
    let copy_spell = put(&mut game, copier, "Negate", Zone::Hand);
    cast(&mut game, copy_spell, Some(Target::Spell(original)));
    resolve_one(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.controller, copier);
    let copied_id = copy.id;
    let copy_object = copy.source.unwrap().id;
    let untouched = game.state.players[p.index()].library.clone();
    let same = put(&mut game, copier, "Grizzly Bears", Zone::Library);
    let mut remainder = game.state.players[copier.index()].library.clone();
    remainder.reverse();
    let top = put(&mut game, copier, "Island", Zone::Library);
    respond(&mut game, p, Target::Spell(copy_object));
    let mut expected = random_mill(1);
    game.state.rng = expected;
    expected.below(3);
    expected.shuffle(&mut remainder);
    resolve_one(&mut game);
    assert!(game.state.stack.iter().all(|row| row.id != copied_id));
    assert_eq!(game.object_view(original).zone, Zone::Stack);
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    assert_eq!(game.object_view(same).zone, Zone::Library);
    assert_eq!(game.state.players[copier.index()].library, remainder);
    assert_eq!(game.state.players[p.index()].library, untouched);
    assert_eq!(game.state.rng, expected);
    assert!(game.observe(copier).resolution_free_casts.is_none());
}
