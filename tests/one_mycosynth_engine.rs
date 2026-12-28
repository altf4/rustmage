//! Continuous artifact typing follows the rules object and its zone.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const MYCOSYNTH: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::ControlledNonlandPermanentsAreArtifacts],
    }],
    ..CardRules::EMPTY
};
const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Search(SearchSpec {
            filter: SearchFilter::AllOf(&[
                SearchFilter::Artifact,
                SearchFilter::KindsManaValue {
                    kinds: 16,
                    minimum: 1,
                    maximum: 3,
                },
            ]),
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        })],
    ),
    ..CardRules::EMPTY
};
const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 16,
            excluded: 0,
        }),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
const MANA: Mana = [0, 0, 0, 1, 0, 1];
const SUPPLIER: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Tagged {
        production: &ManaProduction::Fixed(MANA),
        quality: &ManaQuality {
            restriction: ManaRestriction::ArtifactSpell,
            spell_bonus: ManaSpellBonus::None,
            retention: ManaRetention::Step,
        },
    })],
    sorcery: false,
    once_per_turn: false,
};
const SUPPLY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[SUPPLIER],
    ..CardRules::EMPTY
};
const SACRIFICE_SUPPLY: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        ..SUPPLIER
    }],
    ..MYCOSYNTH
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn artifact(game: &Game, card: CardId) -> bool {
    game.object_view(card).kinds & 16 != 0
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn resolve_x(game: &mut Game, spell: CardId, x: u32) {
    act(game, Action::AnnounceCast { card: spell });
    act(game, Action::ChooseX { value: x });
    pay(game);
    if matches!(game.state.pending, Pending::CastCosts { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseCastCost { .. })
        });
    }
    passes(game);
}

#[test]
fn portent_can_assign_two_creature_cards_to_different_effective_types() {
    let _rules = fixture_rules::activate(&[(named("Candy Trail"), &MYCOSYNTH)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        let hidden = put(&mut game, player, "Shock", Zone::Library);
        let giant = put(&mut game, player, "Hill Giant", Zone::Library);
        let bear = put(&mut game, player, "Grizzly Bears", Zone::Library);
        let spell = put(&mut game, player, "Portent of Calamity", Zone::Hand);
        let mut absent = game.clone();
        absent.move_object(source, Zone::Exile);

        resolve_x(&mut game, spell, 2);
        let visible = game.observe(player.other()).library_selection.unwrap();
        assert!(visible.public);
        assert_eq!(visible.remaining.len(), 2);
        assert!(visible.remaining.iter().all(|view| view.kinds & 17 == 17));
        assert!(
            !game
                .observe(player.other())
                .objects
                .iter()
                .any(|o| o.id == hidden)
        );

        act(&mut game, Action::SelectLibrary { card: bear });
        let second = Action::SelectLibrary { card: giant };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == second)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, second);
        assert_eq!(game.snapshot(), indexed.snapshot());
        act(&mut game, Action::FinishLibrarySelection);
        assert_eq!(game.object_view(bear).zone, Zone::Hand);
        assert_eq!(game.object_view(giant).zone, Zone::Hand);

        resolve_x(&mut absent, spell, 2);
        act(&mut absent, Action::SelectLibrary { card: bear });
        reject(&mut absent, Action::SelectLibrary { card: giant });
        act(&mut absent, Action::FinishLibrarySelection);
        assert_eq!(absent.object_view(bear).zone, Zone::Hand);
        assert_eq!(absent.object_view(giant).zone, Zone::Graveyard);
    }
}

const fn private_artifact_look(look: LibraryLook) -> LibrarySelectionEffect {
    LibrarySelectionEffect {
        spec: LibrarySelectionSpec {
            look: 0,
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::Kinds(16),
            optional: true,
            reveal: false,
            remainder: LibraryRemainder::Keep,
        },
        look,
        destination: LibraryPickDestination::Hand,
        public: false,
        maximum_mana_value: None,
    }
}

#[test]
fn private_library_looks_stop_at_effective_artifact_kinds() {
    const UNTIL_FIRST: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::SelectLibraryTo(private_artifact_look(
                LibraryLook::UntilKinds(16),
            ))],
        ),
        ..CardRules::EMPTY
    };
    const UNTIL_FIXED_COUNT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::SelectLibraryTo(private_artifact_look(
                LibraryLook::UntilKindsCount {
                    kinds: 16,
                    count: 2,
                },
            ))],
        ),
        ..CardRules::EMPTY
    };
    const UNTIL_DYNAMIC_COUNT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::SelectLibraryTo(private_artifact_look(
                LibraryLook::UntilCount {
                    kinds: 16,
                    amount: AmountValue::Fixed(2),
                },
            ))],
        ),
        ..CardRules::EMPTY
    };
    let opt = named("Opt");
    for (rules, expected) in [
        (&UNTIL_FIRST, 2),
        (&UNTIL_FIXED_COUNT, 4),
        (&UNTIL_DYNAMIC_COUNT, 4),
    ] {
        let _rules = fixture_rules::activate(&[(named("Candy Trail"), &MYCOSYNTH), (opt, rules)]);
        let player = Player::P0;
        let mut game = scenario(player);
        put(&mut game, player, "Candy Trail", Zone::Battlefield);
        put(&mut game, player, "Forest", Zone::Library);
        put(&mut game, player, "Bear Cub", Zone::Library);
        put(&mut game, player, "Shock", Zone::Library);
        let first = put(&mut game, player, "Grizzly Bears", Zone::Library);
        put(&mut game, player, "Island", Zone::Library);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, spell, None);
        passes(&mut game);

        let choice = game.observe(player).library_selection.unwrap();
        assert_eq!(choice.remaining.len(), expected);
        assert!(choice.candidates.contains(&game.object_ref(first)));
        let opponent = game.observe(player.other());
        assert!(opponent.library_selection.is_none());
        assert!(opponent.objects.iter().all(|object| object.id != first));
        act(&mut game, Action::SelectLibrary { card: first });
        act(&mut game, Action::FinishLibrarySelection);
        assert_eq!(game.object_view(first).zone, Zone::Hand);
    }
}

#[test]
fn current_graveyard_kinds_drive_return_and_card_type_counts() {
    let _rules = fixture_rules::activate(&[(named("Candy Trail"), &MYCOSYNTH)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let arena = put(&mut game, player, "Phyrexian Arena", Zone::Graveyard);
    let opposing_arena = put(
        &mut game,
        player.other(),
        "Phyrexian Arena",
        Zone::Graveyard,
    );
    let tarmogoyf = put(&mut game, player.other(), "Tarmogoyf", Zone::Battlefield);
    let spell = put(&mut game, player, "Fix What's Broken", Zone::Hand);
    assert_eq!(stats(&game, tarmogoyf), (3, 4));
    let mut absent = game.clone();
    absent.move_object(source, Zone::Exile);
    assert_eq!(stats(&absent, tarmogoyf), (2, 3));

    resolve_x(&mut game, spell, 3);
    assert_eq!(game.object_view(arena).zone, Zone::Battlefield);
    assert_eq!(game.object_view(opposing_arena).zone, Zone::Graveyard);
    resolve_x(&mut absent, spell, 3);
    assert_eq!(absent.object_view(arena).zone, Zone::Graveyard);
}

#[test]
fn artifact_search_uses_owned_private_types_without_disclosing_them_to_opponent() {
    let _rules =
        fixture_rules::activate(&[(named("Candy Trail"), &MYCOSYNTH), (named("Opt"), &SEARCH)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Candy Trail", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);

    let hand = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let library = put(&mut game, player, "Bear Cub", Zone::Library);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let instant = put(&mut game, player, "Shock", Zone::Library);
    let foe = put(&mut game, opponent, "Bear Cub", Zone::Library);
    let exiled = put(&mut game, player, "Hearth Elemental", Zone::Exile);
    game.remember_face_down_exile(game.object_ref(exiled), 1 << player.index(), None);
    assert!(artifact(&game, hand));
    assert!(artifact(&game, library));
    for card in [land, instant, foe, exiled] {
        assert!(!artifact(&game, card));
    }
    assert!(
        game.observe(opponent)
            .objects
            .iter()
            .all(|o| o.id != hand && o.id != exiled)
    );

    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    assert!(game.observe(opponent).search_choice.is_none());
    let search = game.observe(player).search_choice.unwrap();
    assert!(
        search
            .cards
            .iter()
            .any(|o| o.id == library && o.kinds & 16 != 0)
    );
    for card in [land, instant, foe] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    let action = Action::ChooseSearch { card: library };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    assert!(
        game.observe(opponent)
            .objects
            .iter()
            .all(|o| o.id != library)
    );
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(library).zone, Zone::Hand);
    assert!(artifact(&game, library));

    game.move_object(source, Zone::Graveyard);
    assert!(!artifact(&game, library));
}

#[test]
fn spell_uses_selected_face_and_caster_but_card_uses_its_owner() {
    let _rules = fixture_rules::activate(&[
        (named("Candy Trail"), &MYCOSYNTH),
        (named("Negate"), &COUNTER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let split = put(&mut game, player, "Hearth Elemental", Zone::Hand);
    let counter = put(&mut game, opponent, "Negate", Zone::Hand);
    assert!(artifact(&game, split));

    let mut adventure = game.clone();
    act(&mut adventure, Action::AnnounceAdventure { card: split });
    pay(&mut adventure);
    assert_eq!(adventure.object_view(split).zone, Zone::Stack);
    assert!(!artifact(&adventure, split));
    act(&mut adventure, Action::Pass);
    reject(&mut adventure, Action::AnnounceCast { card: counter });

    cast(&mut game, split, None);
    assert!(artifact(&game, split));
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(split)));
    settle(&mut game);
    assert_eq!(game.object_view(split).zone, Zone::Graveyard);
    assert!(artifact(&game, split));

    let mut foreign = scenario(opponent);
    put(&mut foreign, player, "Candy Trail", Zone::Battlefield);
    let bear = put(&mut foreign, player, "Bear Cub", Zone::Exile);
    assert!(artifact(&foreign, bear));
    foreign.grant_exile_play_permission(opponent, foreign.object_ref(bear), false);
    act(&mut foreign, Action::AnnounceExile { card: bear });
    pay(&mut foreign);
    assert_eq!(foreign.object_view(bear).controller, opponent);
    assert!(!artifact(&foreign, bear));
    settle(&mut foreign);
    assert!(!artifact(&foreign, bear));
    foreign.record_control(foreign.object_ref(bear), player, None);
    assert!(artifact(&foreign, bear));
}

#[test]
fn restricted_mana_funding_rechecks_provider_presence_in_the_projected_world() {
    let player = Player::P1;
    let source_card = named("Candy Trail");
    let supplier = named("Short Bow");
    {
        let _rules = fixture_rules::activate(&[(source_card, &SACRIFICE_SUPPLY)]);
        let mut game = scenario(player);
        let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        let permanent = put(&mut game, player, "Goblin Piker", Zone::Hand);
        game.state.players[player.index()].mana = [0; 6];
        assert!(artifact(&game, permanent));
        reject(&mut game, Action::AnnounceCast { card: permanent });
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    }

    let _rules = fixture_rules::activate(&[(source_card, &MYCOSYNTH), (supplier, &SUPPLY)]);
    let mut game = scenario(player);
    put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let mana = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let permanent = put(&mut game, player, "Goblin Piker", Zone::Hand);
    let instant = put(&mut game, player, "Shock", Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, Action::AnnounceCast { card: instant });
    act(&mut game, Action::AnnounceCast { card: permanent });
    act(
        &mut game,
        Action::ActivateMana {
            card: mana,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: MANA,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(artifact(&game, permanent));
    assert_eq!(game.object_view(permanent).zone, Zone::Battlefield);
}

#[test]
fn reciprocal_artifact_and_land_effects_follow_source_timestamps() {
    let _rules = fixture_rules::activate(&[(named("Candy Trail"), &MYCOSYNTH)]);
    let player = Player::P0;
    for older_toph in [false, true] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let toph = "Toph, the First Metalbender";
        let mycosynth = "Candy Trail";
        let order = if older_toph {
            [toph, mycosynth]
        } else {
            [mycosynth, toph]
        };
        let first = put(&mut game, player, order[0], Zone::Hand);
        let second = put(&mut game, player, order[1], Zone::Hand);
        cast(&mut game, first, None);
        settle(&mut game);
        cast(&mut game, second, None);
        settle(&mut game);
        assert!(artifact(&game, creature));
        assert!(!artifact(&game, land));
        assert_eq!(game.object_view(creature).kinds & 2 != 0, !older_toph);
    }
}

#[test]
fn spell_types_match_kinds_or_subtypes_and_counter_to_the_owner_library() {
    const ANSWER: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::SpellTypes {
                kinds: 1,
                subtypes: &["Aura"],
                excluded_subtypes: &["Dragon"],
                targets_controlled_permanent: false,
            }),
            &[Instruction::CounterToLibraryTop],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &ANSWER)]);
    let p = Player::P0;
    let q = Player::P1;
    for (name, legal) in [
        ("Pacifism", true),
        ("Grizzly Bears", true),
        ("Shivan Dragon", false),
        ("Shock", false),
    ] {
        let mut g = scenario(p);
        let body = put(&mut g, q, "Hill Giant", Zone::Battlefield);
        let victim = put(&mut g, p, name, Zone::Hand);
        let answer = spawn(&mut g, q, opt, Zone::Hand);
        cast(
            &mut g,
            victim,
            matches!(name, "Pacifism" | "Shock").then_some(Target::Card(body)),
        );
        act(&mut g, Action::Pass);
        if legal {
            cast(&mut g, answer, Some(Target::Spell(victim)));
            settle(&mut g);
            assert_eq!(g.top_library_card(p), Some(victim));
            assert_eq!(g.object_view(answer).zone, Zone::Graveyard);
        } else {
            reject(&mut g, Action::AnnounceCast { card: answer });
        }
    }
}
