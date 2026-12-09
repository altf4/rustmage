//! Volshe's tagged mana funds the whole kicked spell from every cast route.
mod support;

use rustmage::{Card, ManaRestrictionView};
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const NO_MANA: Mana = [0; 6];

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};

const MANA_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed(BLUE),
                quality: &ManaQuality {
                    restriction: ManaRestriction::InstantSorceryOrKickedSpell,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: BLUE,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};

const LEGACY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: BLUE,
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const INDEPENDENT: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 0,
            },
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const PAID_OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::ExileTargetCopyCastPaid],
    ),
    ..CardRules::EMPTY
};

const FREE_OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastFilteredHandFree(CastFilter::Permanent)],
    ),
    ..CardRules::EMPTY
};

fn tap(id: CardId) -> Action {
    Action::ActivateMana {
        card: id,
        ability: 0,
        payment: NO_MANA,
        counter_payment: Counters::default(),
        production: BLUE,
    }
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn legacy_kicker_unlocks_tagged_mana_and_declining_cannot_spend_it() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &MANA_SOURCE),
        (Card::GrizzlyBears, &LEGACY),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut root = scenario(player);
        let source = put(&mut root, player, "Hill Giant", Zone::Battlefield);
        let kicked = put(&mut root, player, "Grizzly Bears", Zone::Hand);
        let ordinary = put(&mut root, player, "Bear Cub", Zone::Hand);
        let instant = put(&mut root, player, "Opt", Zone::Hand);
        root.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
        reject(&mut root, Action::AnnounceCast { card: kicked });
        reject(&mut root, Action::AnnounceCast { card: ordinary });

        // One tagged blue pays the kicker and the other can pay the printed {1}.
        let second = put(&mut root, player, "Hill Giant", Zone::Battlefield);
        let mut floated = root.clone();
        act(&mut floated, tap(source));
        act(&mut floated, tap(second));
        assert_eq!(
            floated.observe(player).mana_lots[0].restriction,
            ManaRestrictionView::InstantSorceryOrKickedSpell
        );
        reject(&mut floated, Action::AnnounceCast { card: ordinary });
        let mut cantrip = floated.clone();
        act(&mut cantrip, Action::AnnounceCast { card: instant });
        pay(&mut cantrip);
        let mut activation = floated.clone();
        let activate = Action::AnnounceActivate {
            card: source,
            ability: 1,
            counter_payment: Counters::default(),
        };
        reject(&mut activation, activate.clone());
        activation.state.players[player.index()].mana[1] += 1;
        assert!(activation.legal_actions().contains(&activate));

        for (mut game, preloaded) in [(root, false), (floated, true)] {
            act(&mut game, Action::AnnounceCast { card: kicked });
            reject(&mut game, Action::ChooseKicker { pay: false });
            let choice = Action::ChooseKicker { pay: true };
            let saved = game.snapshot();
            let revision = game.revision();
            let index = game
                .legal_actions()
                .iter()
                .position(|candidate| *candidate == choice)
                .unwrap();
            let mut indexed = game.clone();
            indexed.apply_index(player, revision, index).unwrap();
            act(&mut game, choice);
            assert_eq!(indexed.snapshot(), game.snapshot());
            indexed.restore(&saved).unwrap();
            if !preloaded {
                act(&mut game, tap(source));
                act(&mut game, tap(second));
            }
            pay(&mut game);
            let cast = game.state.stack.last().unwrap().cast.unwrap();
            assert_eq!(cast.kicker, Some(true));
            assert_eq!(cast.payment, [0, 2, 0, 0, 1, 0]);
        }
    }
}

#[test]
fn independently_kicked_paid_resolution_copy_uses_restricted_blue_in_its_base_cost() {
    let permanent = Card::from_name("Picklock Prankster").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &MANA_SOURCE),
        (permanent, &INDEPENDENT),
        (Card::Divination, &PAID_OFFER),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let original = spawn(&mut game, player.other(), permanent, Zone::Graveyard);
    let offer = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, offer, Some(Target::Card(original)));
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
    resolve_top(&mut game);

    let copy = game.state.resolution_free_casts.as_ref().unwrap().remaining[0];
    assert_ne!(copy.card, original);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: copy,
            face: CastFace::Normal,
        },
    );
    for slots in [0, 2, 3] {
        reject(&mut game, Action::ChooseKickerCosts { slots });
    }
    act(&mut game, Action::ChooseKickerCosts { slots: 1 });
    act(&mut game, tap(source));
    let total = game.mana_payment_domain().unwrap();
    assert_eq!(total.required, [1, 1, 0, 0, 0, 0]);
    assert_eq!(total.generic, 1);
    pay(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.origin, Zone::Exile);
    assert_eq!(cast.kicker_slots, Some(1));
    assert_eq!(cast.payment, [1, 1, 0, 0, 0, 1]);
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert!(game.object_view(copy.card).is_token());
}

#[test]
fn free_cast_during_resolution_still_allows_tagged_mana_for_kicker() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &MANA_SOURCE),
        (Card::GrizzlyBears, &LEGACY),
        (Card::Divination, &FREE_OFFER),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let offer = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, offer, None);
    game.state.players[player.index()].mana = NO_MANA;
    resolve_top(&mut game);

    let object = game.object_ref(spell);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseKicker { pay: false });
    pay(&mut declined);
    let cast = declined.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.kicker, Some(false));
    assert_eq!(cast.payment, NO_MANA);

    act(&mut game, Action::ChooseKicker { pay: true });
    act(&mut game, tap(source));
    pay(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.kicker, Some(true));
    assert_eq!(cast.payment, BLUE);
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert!(game.on_battlefield(spell));
}
