use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

use crate::support::*;

const KAYA: Card = Card::from_catalogue_id(9305);
const TIBALT: Card = Card::from_catalogue_id(9306);
const TYVAR: Card = Card::from_catalogue_id(9307);

fn replay(game: &mut Game, action: Action) {
    let player = game.actor().unwrap();
    let before = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

fn emblem(game: &Game, controller: Player, factory: Card) -> ObjectRef {
    let found = |viewer| {
        let view = game.observe(viewer);
        let row = view.objects.iter().find(|o| o.card == factory).unwrap();
        assert_eq!((row.zone, row.controller), (Zone::Command, controller));
        row.reference
    };
    let reference = found(controller);
    assert_eq!(found(controller.other()), reference);
    reference
}

fn token(game: &mut Game, player: Player, factory: Card) -> CardId {
    game.create_tokens(player, factory, 1, false);
    game.controlled_token_ids(player)
        .find(|id| game.object_view(*id).card == factory)
        .unwrap()
}

#[test]
fn the_new_creature_factories_create_their_own_colors_types_and_keywords() {
    let rows: &[(u16, _, _, _, &[_], _)] = &[
        (
            9294,
            "Angel Warrior Token",
            1,
            (4, 4),
            &["Angel", "Warrior"],
            Keywords::FLYING.union(Keywords::VIGILANCE),
        ),
        (
            9295,
            "Human Warrior Token",
            1,
            (1, 1),
            &["Human", "Warrior"],
            Keywords::NONE,
        ),
        (
            9296,
            "Giant Wizard Token",
            2,
            (4, 4),
            &["Giant", "Wizard"],
            Keywords::NONE,
        ),
        (
            9297,
            "Shapeshifter Token",
            2,
            (2, 2),
            &["Shapeshifter", "Elf", "God", "Giant"],
            Keywords::CHANGELING,
        ),
        (
            9298,
            "Zombie Berserker Token",
            4,
            (2, 2),
            &["Zombie", "Berserker"],
            Keywords::NONE,
        ),
        (
            9299,
            "Demon Berserker Token",
            8,
            (2, 3),
            &["Demon", "Berserker"],
            Keywords::MENACE,
        ),
        (
            9300,
            "Dwarf Berserker Token",
            8,
            (2, 1),
            &["Dwarf", "Berserker"],
            Keywords::NONE,
        ),
        (9301, "Cat Token", 16, (2, 2), &["Cat"], Keywords::NONE),
        (
            9302,
            "Troll Warrior Token",
            16,
            (4, 4),
            &["Troll", "Warrior"],
            Keywords::TRAMPLE,
        ),
    ];
    for owner in [Player::P0, Player::P1] {
        let mut game = scenario(owner);
        for &(id, name, colors, body, subtypes, keywords) in rows {
            let card = token(&mut game, owner, Card::from_catalogue_id(id));
            for viewer in [owner, owner.other()] {
                let view = game.observe(viewer);
                let object = view.objects.iter().find(|o| o.id == card).unwrap();
                assert_eq!(
                    (object.name, object.colors, object.keywords),
                    (name, colors, keywords)
                );
                assert_eq!((object.power, object.toughness), body);
                assert!(object.is_creature() && object.is_token() && !object.tapped);
                assert!(subtypes.iter().all(|kind| object.has_subtype(kind)));
            }
        }
    }
}

#[test]
fn each_named_artifact_factory_taps_for_any_one_color_of_snow_mana() {
    for (id, name) in [(9303, "Icy Manalith"), (9304, "Replicated Ring")] {
        let player = Player::P1;
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let card = token(&mut game, player, Card::from_catalogue_id(id));
        let source = game.object_ref(card);
        let object = game.object_view(card);
        assert_eq!((object.name, object.colors, object.kinds), (name, 0, 16));
        assert!(object.snow && object.is_token() && !object.tapped);
        for color in 0..5 {
            let mut branch = game.clone();
            let mut amount = [0; 6];
            amount[color] = 1;
            let action = branch
                .legal_actions()
                .into_iter()
                .find(|a| {
                    matches!(a, Action::ActivateMana { card: id, production, .. }
                    if *id == card && (*production == amount || *production == [0; 6]))
                })
                .unwrap();
            replay(&mut branch, action);
            if matches!(branch.state.pending, Pending::EffectMana { .. }) {
                reject(
                    &mut branch,
                    Action::ChooseMana {
                        production: [0, 0, 0, 0, 0, 1],
                    },
                );
                replay(&mut branch, Action::ChooseMana { production: amount });
            }
            assert_eq!(branch.state.players[player.index()].mana, amount);
            assert!(branch.object_view(card).tapped);
            assert!(branch.mana_lots(player).iter().any(|lot| {
                lot.quality.producer == Some(source)
                    && lot.quality.snow_source
                    && lot.amounts == amount.map(u128::from)
            }));
            assert!(
                branch.observe(player).mana_lots.iter().any(|lot| {
                    lot.player == player && lot.snow_source && lot.amounts == amount
                })
            );
        }
    }
}

#[test]
fn kayas_emblem_offers_each_owned_zone_in_private_at_its_controllers_upkeep() {
    let p = Player::P0;
    let mut game = scenario(p);
    let legendary = "Hazoret, Godseeker";
    let hand = put(&mut game, p, legendary, Zone::Hand);
    let graveyard = put(&mut game, p, legendary, Zone::Graveyard);
    let exile = put(&mut game, p, legendary, Zone::Exile);
    let foreign = put(&mut game, p.other(), legendary, Zone::Exile);
    let ordinary = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    game.create_emblem(p, KAYA);
    emblem(&game, p, KAYA);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(matches!(
        game.state.pending,
        Pending::ResolutionCasts { .. }
    ));
    assert!(game.observe(p.other()).resolution_free_casts.is_none());
    let foreign = game.object_ref(foreign);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: foreign,
            face: CastFace::Normal,
        },
    );
    let ordinary = game.object_ref(ordinary);
    reject(
        &mut game,
        Action::CastFreeDuringResolution {
            object: ordinary,
            face: CastFace::Normal,
        },
    );

    let mut declined = game.clone();
    replay(&mut declined, Action::FinishResolutionCasts);
    assert_eq!(declined.object_view(hand).zone, Zone::Hand);
    for (id, origin) in [
        (hand, Zone::Hand),
        (graveyard, Zone::Graveyard),
        (exile, Zone::Exile),
    ] {
        let mut branch = game.clone();
        let object = branch.object_ref(id);
        let face = CastFace::Normal;
        let action = if origin == Zone::Hand {
            Action::CastFreeDuringResolution { object, face }
        } else {
            Action::CastExiledDuringResolution { object, face }
        };
        replay(&mut branch, action);
        if matches!(branch.state.pending, Pending::PayCosts { .. }) {
            pay(&mut branch);
        }
        let cast = branch.state.stack.last().unwrap().cast.unwrap();
        assert_eq!((cast.origin, cast.payment), (origin, [0; 6]));
        assert!(
            branch.legal_actions().iter().all(|action| {
                matches!(action, Action::FinishResolutionCasts | Action::Concede)
            })
        );
        replay(&mut branch, Action::FinishResolutionCasts);
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Battlefield);
    }
}

#[test]
fn tyvars_emblem_grants_haste_to_the_cast_elf_and_draws_even_if_it_is_countered() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    root.create_emblem(p, TYVAR);
    let command = emblem(&root, p, TYVAR);
    for (name, is_elf) in [
        ("Llanowar Elves", true),
        ("Three Tree Mascot", true),
        ("Grizzly Bears", false),
    ] {
        let mut game = root.clone();
        let creature = put(&mut game, p, name, Zone::Hand);
        let before = game.state.players[p.index()].cards_drawn_this_turn;
        cast(&mut game, creature, None);
        if is_elf {
            assert_eq!(
                game.state.stack.last().unwrap().source.unwrap().object,
                command
            );
            let mut countered = game.clone();
            if countered.actor() != Some(q) {
                act(&mut countered, Action::Pass);
            }
            let counter = put(&mut countered, q, "Counterspell", Zone::Hand);
            cast(&mut countered, counter, Some(Target::Spell(creature)));
            settle(&mut countered);
            assert_eq!(countered.object_view(creature).zone, Zone::Graveyard);
            assert_eq!(
                countered.state.players[p.index()].cards_drawn_this_turn,
                before + 2
            );
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].cards_drawn_this_turn,
            before + if is_elf { 2 } else { 0 }
        );
        assert_eq!(
            game.object_view(creature)
                .keywords
                .contains(Keywords::HASTE),
            is_elf
        );
        game.begin_step(Step::End);
        game.prepare_triggers();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(
            !game
                .object_view(creature)
                .keywords
                .contains(Keywords::HASTE)
        );
    }
}

const EXILE_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Each,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Remember,
            },
            Instruction::GrantRememberedExilesToEntryEmblem,
        ],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn tibalts_emblem_keeps_only_its_linked_cards_playable_at_normal_cost_with_any_color() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXILE_SOURCE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, p, "Mountain", Zone::Library);
    let spell = put(&mut game, p.other(), "Loan Shark", Zone::Library);
    let unrelated = put(&mut game, p.other(), "Loan Shark", Zone::Exile);
    game.create_linked_entry_emblem(game.object_ref(source), TIBALT);
    let command = emblem(&game, p, TIBALT);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    game.move_object(source, Zone::Graveyard);
    assert_eq!(
        game.observe(p)
            .exile_permissions
            .iter()
            .filter(|r| r.source == Some(command))
            .count(),
        2
    );
    reject(&mut game, Action::AnnounceExile { card: unrelated });
    replay(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 4, 0, 0];
    replay(&mut game, Action::AnnounceExile { card: spell });
    pay(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert!(cast.spend_any_color);
    assert_eq!(cast.payment, [0, 0, 0, 4, 0, 0]);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    assert_eq!(game.object_view(spell).controller, p);
}
