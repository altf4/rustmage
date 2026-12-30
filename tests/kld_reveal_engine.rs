//! A public reveal prefix, ordered artifact entry, and source-aware damage.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const EXPERIMENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SelectLibraryToRememberEntryCount {
                effect: LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Kinds(ARTIFACT_KIND),
                        optional: false,
                        reveal: true,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::UntilMatch(LibrarySelectionFilter::Kinds(ARTIFACT_KIND)),
                    destination: LibraryPickDestination::Battlefield,
                    public: true,
                    maximum_mana_value: None,
                },
                kinds: ARTIFACT_KIND,
            },
            Instruction::DamagePlayers(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};

const CHOOSE: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEnters,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

const SHIELD: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::PreventControllerDamageWithCounterPerSource(CounterKind::Incarnation),
        )],
    }],
    ..CardRules::EMPTY
};

fn named(s: &str) -> Card {
    Card::from_name(s).unwrap()
}

fn begin(game: &mut Game) {
    let spell = spawn(game, P, named("Divination"), Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_legacy_selection(game: &mut Game) {
    if !matches!(game.state.pending, Pending::EffectLibrarySelection { .. }) {
        return;
    }
    if let Some(pick) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::SelectLibrary { .. }))
    {
        act(game, pick);
    }
    act(game, Action::FinishLibrarySelection);
}

fn public_reveals(game: &Game) -> Vec<Card> {
    game.observe(Q)
        .zone_reveals
        .into_iter()
        .map(|event| {
            assert_eq!(event.owner, P);
            assert_eq!(event.from, Zone::Library);
            event.card
        })
        .collect()
}

#[test]
fn reveal_count_survives_a_public_artifact_entry_and_precedes_its_trigger() {
    let _rules = fixture_rules::activate(&[
        (named("Divination"), &EXPERIMENT),
        (named("Mind Stone"), &CHOOSE),
    ]);
    let mut game = scenario(P);
    let unrevealed = game.state.players[P.index()].library.to_vec();
    let first_artifact = put(&mut game, P, "Mind Stone", Zone::Library);
    let second = put(&mut game, P, "Forest", Zone::Library);
    let first = put(&mut game, P, "Shock", Zone::Library);

    begin(&mut game);
    finish_legacy_selection(&mut game);
    assert!(matches!(game.state.pending, Pending::EntryValue { .. }));
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.object_view(first_artifact).zone, Zone::Library);
    let early_reveals = public_reveals(&game);
    let action = Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(ChoiceColor::Red),
    };
    let snapshot = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, revision, index).unwrap();
    let mut rng = game.state.rng;
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());

    assert_eq!(game.object_view(first_artifact).zone, Zone::Battlefield);
    assert_eq!(game.state.players[P.index()].life, 17);
    assert_eq!(
        early_reveals,
        [named("Shock"), named("Forest"), named("Mind Stone")]
    );
    let mut rest = [first, second];
    rng.shuffle(&mut rest);
    let expected = rest.into_iter().rev().chain(unrevealed).collect::<Vec<_>>();
    assert_eq!(game.state.players[P.index()].library.to_vec(), expected);
    assert_eq!(game.state.rng, rng);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 18);
}

#[test]
fn a_miss_randomizes_the_whole_library_and_uses_its_full_reveal_count() {
    let _rules = fixture_rules::activate(&[(named("Divination"), &EXPERIMENT)]);
    let mut game = scenario(P);
    put(&mut game, P, "Shock", Zone::Library);
    put(&mut game, P, "Island", Zone::Library);
    let mut revealed = game.state.players[P.index()]
        .library
        .iter()
        .rev()
        .copied()
        .collect::<Vec<_>>();
    let faces: Vec<_> = revealed
        .iter()
        .map(|&id| game.object_view(id).card)
        .collect();
    let mut rng = game.state.rng;
    begin(&mut game);
    finish_legacy_selection(&mut game);
    assert_eq!(
        game.state.players[P.index()].life,
        20 - revealed.len() as i128
    );
    assert_eq!(public_reveals(&game), faces);
    rng.shuffle(&mut revealed);
    revealed.reverse();
    assert_eq!(game.state.players[P.index()].library.to_vec(), revealed);
    assert_eq!(game.state.rng, rng);
}

struct ResetPrevention;
impl Drop for ResetPrevention {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
    }
}

#[test]
fn the_found_artifact_prevents_damage_if_it_enters_and_counts_if_it_cannot() {
    let _rules = fixture_rules::activate(&[
        (named("Divination"), &EXPERIMENT),
        (named("Mind Stone"), &SHIELD),
    ]);
    let mut game = scenario(P);
    let artifact = put(&mut game, P, "Mind Stone", Zone::Library);
    let top = put(&mut game, P, "Shock", Zone::Library);

    let mut prevented = game.clone();
    {
        let _reset = ResetPrevention;
        zone_replacements::TEST_PREVENT_ZONE_MOVE
            .with(|slot| slot.set(Some(prevented.object_ref(artifact))));
        begin(&mut prevented);
        finish_legacy_selection(&mut prevented);
    }
    assert_eq!(prevented.object_view(artifact).zone, Zone::Library);
    assert_eq!(prevented.top_library_card(P), Some(artifact));
    assert_eq!(prevented.state.players[P.index()].library[0], top);
    assert_eq!(prevented.state.players[P.index()].life, 18);

    begin(&mut game);
    finish_legacy_selection(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.counter_count(artifact, CounterKind::Incarnation), 1);
}
