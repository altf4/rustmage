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
