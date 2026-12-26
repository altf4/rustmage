//! Owned hand reveal and exact exile choices.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BINDING: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[Instruction::RevealTargetHandDiscardOrMoveExileToGraveyard],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn hand_reveal_and_exile_fallback_are_exclusive_exact_choices() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &BINDING)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let nonland = put(&mut game, opponent, "Murder", Zone::Hand);
    let land = put(&mut game, opponent, "Forest", Zone::Hand);
    let public = put(&mut game, opponent, "Hill Giant", Zone::Exile);
    let hidden = put(&mut game, opponent, "Opt", Zone::Exile);
    let ours = put(&mut game, player, "Opt", Zone::Exile);
    let [nonland, land, public, hidden, ours] =
        [nonland, land, public, hidden, ours].map(|id| game.object_ref(id));
    game.remember_face_down_exile(hidden, 1 << opponent.index(), None);

    cast(&mut game, spell, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    for viewer in [player, opponent] {
        let view = game.observe(viewer);
        assert!(view.known_hand.contains(&nonland));
        assert!(view.known_hand.contains(&land));
    }
    reject(&mut game, Action::ChooseHandCard { object: Some(land) });
    let mut discard = game.clone();
    act(
        &mut discard,
        Action::ChooseHandCard {
            object: Some(nonland),
        },
    );
    assert_eq!(discard.object_view(nonland.card).zone, Zone::Graveyard);
    assert_eq!(discard.object_view(public.card).zone, Zone::Exile);

    act(&mut game, Action::ChooseHandCard { object: None });
    reject(&mut game, Action::ChooseEffectObject { object: hidden });
    reject(&mut game, Action::ChooseEffectObject { object: ours });
    let saved = game.snapshot();
    let revision = game.revision();
    let action = Action::ChooseEffectObject { object: public };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut raw = game.clone();
    act(&mut raw, action);
    game.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), raw.snapshot());
    assert_eq!(game.object_view(public.card).zone, Zone::Graveyard);
    assert_eq!(game.object_view(nonland.card).zone, Zone::Hand);
    game.restore(&saved).unwrap();
    act(&mut game, Action::ChooseOptional { accept: false });
    assert_eq!(game.object_view(public.card).zone, Zone::Exile);
}

const COMBAT_LOOK: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedDealtCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::SelectLibraryToExileRemember(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::ExcludingKinds(2),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Amount(AmountValue::CreatureCombatDamageAmount),
                destination: LibraryPickDestination::Exile,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::CastRememberedExileFree,
        ],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn attached_combat_damage_looks_privately_then_offers_only_the_exact_exile() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &COMBAT_LOOK)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let dealer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let below = put(&mut game, player, "Healer's Hawk", Zone::Library);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let selected = put(&mut game, player, "Hill Giant", Zone::Library);
    let top = put(&mut game, player, "Murder", Zone::Library);
    let unrelated = put(&mut game, player, "Hill Giant", Zone::Exile);
    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(dealer)));

    let source = game.damage_source(dealer);
    game.apply_damage_batch(&[
        DamageEvent {
            preventable: true,
            source,
            target: Target::Player(opponent),
            amount: 3,
            combat: true,
        },
        DamageEvent {
            preventable: true,
            source,
            target: Target::Card(blocker),
            amount: 1,
            combat: true,
        },
    ]);
    game.give_priority();
    game.prepare_triggers();
    pass_pair(&mut game);
    let view = game.observe(player).library_selection.unwrap();
    assert_eq!(
        view.remaining.iter().map(|row| row.id).collect::<Vec<_>>(),
        [top, selected, land]
    );
    assert!(game.observe(opponent).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: land });
    let mut no_pick = game.clone();
    act(&mut no_pick, Action::FinishLibrarySelection);
    assert!(no_pick.state.resolution_free_casts.is_none());
    assert_eq!(no_pick.top_library_card(player), Some(below));
    act(&mut game, Action::SelectLibrary { card: selected });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.top_library_card(player), Some(below));
    let unrelated = game.object_ref(unrelated);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: unrelated,
            face: CastFace::Normal,
        },
    );
    let exact = game.object_ref(selected);
    game.state.players[player.index()].mana = [0; 6];
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: exact,
            face: CastFace::Normal,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(selected).zone, Zone::Battlefield);
}

const REVEAL_AFTER_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        program: &[Instruction::Damage(1)],
        sorcery: false,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: false,
            opponent_only: true,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 2 },
            Instruction::RevealHandCheckDistinctManaValues {
                minimum: 6,
                skip: 1,
            },
            Instruction::LoseGame(PlayerSet::DamagedPlayer),
        ],
    }],
    ..CardRules::EMPTY
};
const RESPONSE_DRAW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn optional_damage_reveal_uses_the_whole_live_hand_and_distinct_mana_values() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &REVEAL_AFTER_DAMAGE),
        (opt, &RESPONSE_DRAW),
    ]);
    for p in [Player::P0, Player::P1] {
        let opponent = p.other();
        let mut game = scenario(p);
        let source = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let hand = [
            "Forest",
            "Shock",
            "Mind Spring",
            "Abrade",
            "Murder",
            "Serra Angel",
        ]
        .map(|name| put(&mut game, p, name, Zone::Hand));
        let draw = spawn(&mut game, p, opt, Zone::Hand);
        let room = put(
            &mut game,
            p,
            "Bottomless Pool // Locker Room",
            Zone::Library,
        );
        let activate = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let deal = |g: &mut Game, recipient| {
            act(g, activate.clone());
            act(
                g,
                Action::ChooseTarget {
                    target: Target::Player(recipient),
                },
            );
            if matches!(g.state.pending, Pending::PayCosts { .. }) {
                pay(g);
            }
            pass_pair(g);
        };

        let mut own_damage = game.clone();
        deal(&mut own_damage, p);
        assert!(own_damage.state.stack.is_empty());
        assert_eq!(own_damage.state.players[p.index()].life, 19);

        deal(&mut game, opponent);
        assert_eq!(game.state.players[opponent.index()].life, 19);
        assert_eq!(game.state.stack.len(), 1);
        let mut six_values = game.clone();
        cast(&mut six_values, draw, None);
        pass_pair(&mut six_values);
        assert_eq!(six_values.object_view(room).zone, Zone::Hand);
        pass_pair(&mut six_values);
        assert_eq!(six_values.actor(), Some(p));
        assert!(six_values.observe(opponent).known_hand.is_empty());
        let checkpoint = six_values.snapshot();
        let accept = Action::ChooseOptional { accept: true };
        let choice = six_values
            .legal_actions()
            .iter()
            .position(|a| a == &accept)
            .unwrap();
        let mut indexed = six_values.clone();
        indexed.apply_index(p, indexed.revision(), choice).unwrap();
        act(&mut six_values, accept.clone());
        assert_eq!(six_values.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, Action::ChooseOptional { accept: false });
        assert!(indexed.observe(opponent).known_hand.is_empty());
        assert_eq!(indexed.outcome(), None);
        assert_eq!(six_values.outcome(), Some(Outcome::Winner(p)));
        for card in hand.into_iter().chain([room]) {
            assert!(
                six_values
                    .observe(opponent)
                    .known_hand
                    .contains(&six_values.object_ref(card))
            );
        }

        // Mind Spring has value 2 in hand, like Abrade. Seven cards here
        // supply only five mana values and are still all revealed.
        pass_pair(&mut game);
        act(&mut game, accept);
        assert_eq!(game.outcome(), None);
        for card in hand.into_iter().chain([draw]) {
            assert!(
                game.observe(opponent)
                    .known_hand
                    .contains(&game.object_ref(card))
            );
        }
    }
}
