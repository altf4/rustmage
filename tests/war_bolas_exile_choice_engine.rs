//! The opponent chooses from their private hand and publicly controlled permanents.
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
const WALKER: &str = "Chandra, Awakened Inferno";
const PLUS_ONE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHandOrControlledPermanent,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            },
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn plus_one(game: &mut Game) {
    let source = put(game, P, WALKER, Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 4);
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn the_opponents_single_choice_combines_private_hand_and_controlled_permanents() {
    let walker = Card::from_name(WALKER).unwrap();
    let _rules = fixture_rules::activate(&[(walker, &PLUS_ONE)]);
    let mut game = scenario(P);
    let hand = put(&mut game, Q, "Murder", Zone::Hand);
    let unchosen = put(&mut game, Q, "Hill Giant", Zone::Hand);
    let borrowed = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let native = put(&mut game, Q, "Forest", Zone::Battlefield);
    let caster_hand = put(&mut game, P, "Opt", Zone::Hand);
    let caster_permanent = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let grave = put(&mut game, Q, "Goblin Piker", Zone::Graveyard);
    game.record_control(game.object_ref(borrowed), Q, None);
    game.state.objects[borrowed as usize].gained_keywords = Keywords::HEXPROOF;
    plus_one(&mut game);
    assert_eq!(game.actor(), Some(Q));
    let [hand_ref, unchosen_ref, borrowed_ref, native_ref] =
        [hand, unchosen, borrowed, native].map(|id| game.object_ref(id));
    let own = game.observe(Q).effect_choice.unwrap();
    let public = game.observe(P).effect_choice.unwrap();
    assert_eq!(own.required, [0, 1]);
    assert_eq!(
        own.candidates,
        [hand_ref, unchosen_ref, borrowed_ref, native_ref]
    );
    assert_eq!(public.candidates, [borrowed_ref, native_ref]);
    for id in [caster_hand, caster_permanent, grave] {
        let object = game.object_ref(id);
        reject(&mut game, Action::ChooseEffectObject { object });
    }
    reject(&mut game, Action::ChooseOptional { accept: false });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(borrowed),
        },
    );

    let before = game.snapshot();
    for object in [hand_ref, borrowed_ref] {
        let action = Action::ChooseEffectObject { object };
        let mut raw = game.clone();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        indexed.apply_index(Q, indexed.revision(), index).unwrap();
        act(&mut raw, action.clone());
        assert_eq!(indexed.snapshot(), raw.snapshot());
        indexed.restore(&before).unwrap();
        act(&mut indexed, action);
        assert_eq!(indexed.snapshot(), raw.snapshot());
        let spectator = raw.observe(P);
        let visible = spectator
            .objects
            .iter()
            .find(|view| view.id == object.card)
            .unwrap();
        assert_eq!(visible.zone, Zone::Exile);
        assert_eq!(visible.owner, if object == borrowed_ref { P } else { Q });
        assert!(spectator.objects.iter().all(|view| view.id != unchosen));
        assert_eq!(raw.object_view(native).zone, Zone::Battlefield);
        assert_eq!(
            raw.object_view(hand).zone,
            if object == hand_ref {
                Zone::Exile
            } else {
                Zone::Hand
            }
        );
        assert_eq!(
            raw.object_view(borrowed).zone,
            if object == borrowed_ref {
                Zone::Exile
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn an_empty_zone_does_not_allow_declining_the_other_zone() {
    let walker = Card::from_name(WALKER).unwrap();
    let _rules = fixture_rules::activate(&[(walker, &PLUS_ONE)]);
    for zone in [None, Some(Zone::Hand), Some(Zone::Battlefield)] {
        let mut game = scenario(P);
        let expected = zone.map(|zone| put(&mut game, Q, "Bear Cub", zone));
        plus_one(&mut game);
        if let Some(id) = expected {
            assert_eq!(game.actor(), Some(Q));
            let object = game.object_ref(id);
            assert_eq!(game.observe(Q).effect_choice.unwrap().candidates, [object]);
            reject(&mut game, Action::ChooseOptional { accept: false });
            act(&mut game, Action::ChooseEffectObject { object });
            assert_eq!(game.object_view(id).zone, Zone::Exile);
        } else {
            assert!(game.state.stack.is_empty());
            assert!(game.observe(Q).effect_choice.is_none());
        }
    }
}
