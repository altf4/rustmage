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
        .find(|rng| {
            let mut preview = *rng;
            1 + preview.below(3) as usize == amount
        })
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
            assert_eq!(
                declined.state.players[player.index()].library.as_slice(),
                all
            );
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
            assert_eq!(
                game.state.players[player.index()].library.as_slice(),
                remaining
            );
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

const GRAVE_CARDS: SacrificeFilter = SacrificeFilter {
    kinds: 0,
    keywords: Keywords::NONE,
    source_only: false,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const CAST_CHAPTER: &[Instruction] = &[
    Instruction::RememberSourceLinkedExiles,
    Instruction::GrantExiledResultAnyColorCastTo(PlayerSet::Controller),
];
const SAGA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(4)),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileOnePerGraveyardLinked { kinds: 1 | 64 },
                    players: PlayerSet::Controller,
                    filter: GRAVE_CARDS,
                    amount: 0,
                    optional_skip: None,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: CAST_CHAPTER,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: CAST_CHAPTER,
        },
    ],
    ..CardRules::EMPTY
};
const NO_GRAVE_EXILE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};

fn saga(game: &mut Game, player: Player) -> CardId {
    let saga = put(game, player, "Three Blind Mice", Zone::Hand);
    cast(game, saga, None);
    resolve_one(game);
    resolve_one(game);
    saga
}

fn select_exile(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    replay(game, Action::SelectResolutionExile { object });
}

fn chapter(game: &mut Game) {
    game.begin_step(Step::Main1);
    game.prepare_triggers();
}

#[test]
fn each_graveyard_offers_its_whole_matching_pool_and_selections_are_private_until_the_batch_moves()
{
    let _rules = fixture_rules::activate(&[(Card::from_name("Three Blind Mice").unwrap(), &SAGA)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let walker = put(&mut game, p, "Liliana of the Veil", Zone::Graveyard);
        let duplicate_owner = put(&mut game, p, "Hill Giant", Zone::Graveyard);
        let foreign = put(&mut game, p.other(), "Grizzly Bears", Zone::Library);
        let instant = put(&mut game, p.other(), "Shock", Zone::Graveyard);
        let land = put(&mut game, p, "Island", Zone::Library);
        let source = saga(&mut game, p);
        assert_eq!(game.state.players[p.index()].library.len(), 5);
        assert_eq!(game.state.players[p.other().index()].library.len(), 5);
        let candidates = game.observe(p).effect_choice.unwrap();
        assert!(candidates.optional);
        assert_eq!(candidates.amount, 2);
        for card in [walker, duplicate_owner, foreign] {
            assert!(candidates.candidates.contains(&game.object_ref(card)));
        }
        for card in [instant, land] {
            let object = game.object_ref(card);
            reject(&mut game, Action::SelectResolutionExile { object });
        }
        let mut left = game.clone();
        let mut right = game.clone();
        select_exile(&mut left, walker);
        select_exile(&mut right, foreign);
        let left_view = left.observe(p.other());
        let right_view = right.observe(p.other());
        assert_eq!(
            serde_json::to_value(&left_view).unwrap(),
            serde_json::to_value(&right_view).unwrap()
        );
        assert_eq!(format!("{left_view:?}"), format!("{right_view:?}"));
        assert!(left.observe(p.other()).effect_choice.is_none());
        assert_eq!(left.object_view(walker).zone, Zone::Graveyard);
        let second_own = left.object_ref(duplicate_owner);
        reject(
            &mut left,
            Action::SelectResolutionExile { object: second_own },
        );
        for mask in 0..4 {
            let mut selected = game.clone();
            for (bit, card) in [(1, walker), (2, foreign)] {
                if mask & bit != 0 {
                    select_exile(&mut selected, card);
                }
            }
            replay(&mut selected, Action::FinishEffectChoice);
            for (bit, card) in [(1, walker), (2, foreign)] {
                let wanted = mask & bit != 0;
                assert_eq!(selected.object_view(card).zone == Zone::Exile, wanted);
                for viewer in [p, p.other()] {
                    let view = selected.observe(viewer);
                    assert_eq!(
                        view.linked_exile
                            .iter()
                            .any(|row| row.source == selected.object_ref(source)
                                && row.exiled == selected.object_ref(card)),
                        wanted,
                    );
                    assert!(view.exile_permissions.is_empty());
                }
            }
        }
    }
}

#[test]
fn each_chapter_grants_the_live_cards_until_cleanup_and_can_resolve_after_its_saga_leaves() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Three Blind Mice").unwrap(), &SAGA)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let walker = put(&mut game, p, "Liliana of the Veil", Zone::Graveyard);
    let foreign = put(
        &mut game,
        p.other(),
        "Flamescroll Celebrant",
        Zone::Graveyard,
    );
    let unrelated = put(&mut game, p.other(), "Grizzly Bears", Zone::Exile);
    let source = saga(&mut game, p);
    select_exile(&mut game, foreign);
    select_exile(&mut game, walker);
    replay(&mut game, Action::FinishEffectChoice);
    chapter(&mut game);
    assert!(game.observe(p).exile_permissions.is_empty());
    resolve_one(&mut game);
    for viewer in [p, p.other()] {
        let observed = game.observe(viewer);
        assert_eq!(observed.exile_permissions.len(), 2);
        for card in [walker, foreign] {
            let permission = observed
                .exile_permissions
                .iter()
                .find(|row| row.object == game.object_ref(card))
                .unwrap();
            assert_eq!(permission.player, p);
            assert!(
                permission.spend_any_color && permission.cast_only && !permission.spend_any_mana
            );
        }
    }
    reject(&mut game, Action::AnnounceExile { card: unrelated });
    let mut cast_back = game.clone();
    let shock = put(&mut cast_back, p, "Shock", Zone::Hand);
    cast(&mut cast_back, shock, Some(Target::Player(p.other())));
    cast_back.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
    reject(&mut cast_back, Action::AnnounceExile { card: foreign });
    replay(&mut cast_back, Action::AnnounceBack { card: foreign });
    pay(&mut cast_back);
    let back = cast_back.state.stack.last().unwrap();
    assert_eq!(back.controller, p);
    assert_eq!(back.source.unwrap().card.name(), "Revel in Silence");
    assert_eq!(back.cast.unwrap().payment, [0, 0, 0, 2, 0, 0]);

    let first_turn = game.state.turn;
    game.begin_step(Step::End);
    for _ in 0..48 {
        if game.state.turn > first_turn {
            assert!(game.observe(p).exile_permissions.is_empty());
        }
        if game.state.turn > first_turn && game.state.active == p && !game.state.stack.is_empty() {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    assert_eq!(game.counter_count(source, CounterKind::Lore), 3);
    assert_eq!(game.state.stack.len(), 1);
    if game.actor() != Some(p.other()) {
        act(&mut game, Action::Pass);
    }
    let destroy = put(&mut game, p.other(), "Naturalize", Zone::Hand);
    game.state.players[p.other().index()].mana = [0, 0, 0, 0, 2, 0];
    cast(&mut game, destroy, Some(Target::Card(source)));
    resolve_one(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    game.move_object(walker, Zone::Graveyard);
    game.move_object(walker, Zone::Exile);
    resolve_one(&mut game);
    let permissions = game.observe(p).exile_permissions;
    assert_eq!(permissions.len(), 1);
    assert_eq!(permissions[0].object, game.object_ref(foreign));
    assert_eq!(permissions[0].player, p);
    assert!(permissions[0].cast_only);
    reject(&mut game, Action::AnnounceExile { card: walker });
    game.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
    replay(&mut game, Action::AnnounceExile { card: foreign });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(foreign).zone, Zone::Battlefield);
    assert_eq!(game.object_view(foreign).owner, p.other());
    assert_eq!(game.object_view(foreign).controller, p);
}

#[test]
fn a_different_saga_incarnation_cannot_borrow_old_links_and_exile_prohibitions_apply_after_milling()
{
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Three Blind Mice").unwrap(), &SAGA),
        (Card::from_name("Short Bow").unwrap(), &NO_GRAVE_EXILE),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let victim = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    let first = saga(&mut game, p);
    select_exile(&mut game, victim);
    replay(&mut game, Action::FinishEffectChoice);
    let first_incarnation = game.object_ref(first);
    game.move_object(first, Zone::Hand);
    let newly_milled = put(&mut game, p, "Hill Giant", Zone::Library);
    put(&mut game, p.other(), "Short Bow", Zone::Battlefield);
    cast(&mut game, first, None);
    resolve_one(&mut game);
    resolve_one(&mut game);
    assert_ne!(game.object_ref(first), first_incarnation);
    assert_eq!(game.object_view(newly_milled).zone, Zone::Graveyard);
    assert!(game.observe(p).effect_choice.is_none());
    assert!(
        game.observe(p)
            .linked_exile
            .iter()
            .all(|link| link.source == first_incarnation)
    );
    chapter(&mut game);
    resolve_one(&mut game);
    assert!(game.observe(p).exile_permissions.is_empty());
    reject(&mut game, Action::AnnounceExile { card: victim });
}

#[test]
fn the_chapter_controller_can_cast_a_card_the_previous_controller_exiled() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Three Blind Mice").unwrap(), &SAGA)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let linked = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let source = saga(&mut game, p);
    select_exile(&mut game, linked);
    replay(&mut game, Action::FinishEffectChoice);
    game.begin_step(Step::End);
    for _ in 0..26 {
        if game.state.active == p.other()
            && game.state.step == Step::Main1
            && game.state.pending == Pending::Priority
        {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(p.other()));
    let aura = put(&mut game, p.other(), "Confiscate", Zone::Hand);
    game.state.players[p.other().index()].mana = [0, 6, 0, 0, 0, 0];
    cast(&mut game, aura, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(source).controller, p.other());
    chapter(&mut game);
    resolve_one(&mut game);
    let permissions = game.observe(p).exile_permissions;
    assert_eq!(permissions.len(), 1);
    assert_eq!(permissions[0].player, p.other());
    assert_eq!(permissions[0].object, game.object_ref(linked));
}
