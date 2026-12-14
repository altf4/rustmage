use crate::support::*;
use rustmage::ManaRestrictionView;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const CHOICES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: BLUE,
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCastKicked,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
const fn observer(filter: CastFilter, program: &'static [Instruction]) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program,
    }
}
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        observer(
            CastFilter::Kicked,
            &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ),
        observer(
            CastFilter::FirstKicked,
            &[Instruction::GainLife(PlayerSet::Controller, 10)],
        ),
    ],
    ..CardRules::EMPTY
};
const MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(2),
            quality: &ManaQuality {
                restriction: ManaRestriction::KickedSpell,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
const LOOK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 3,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::HasKicker,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(3),
            destination: LibraryPickDestination::Hand,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
const RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::HasKicker,
        }),
        &[Instruction::ReturnToHand],
    ),
    ..CardRules::EMPTY
};

fn order(game: &mut Game) {
    for _ in 0..8 {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("unexpected repeated trigger ordering");
}

fn cast_shock(game: &mut Game, actor: Player, kicked: bool) -> CardId {
    let id = spawn(game, actor, Card::Shock, Zone::Hand);
    act(game, Action::AnnounceCast { card: id });
    act(game, Action::ChooseKicker { pay: kicked });
    pay(game);
    order(game);
    id
}

#[test]
fn the_kicked_cast_is_counted_once_even_if_countered_or_copied() {
    let p = Player::P0;
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &CHOICES), (observer, &OBSERVER)]);
    let mut game = scenario(p);
    spawn(&mut game, p, observer, Zone::Battlefield);
    cast_shock(&mut game, p, false);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    let spell = cast_shock(&mut game, p, true);
    assert_eq!(game.state.stack.len(), 4);
    assert_eq!(game.state.players[p.index()].turn_facts.kicked_casts, 1);
    let mut counter = game.clone();
    act(&mut counter, Action::Pass);
    let negate = put(&mut counter, p.other(), "Negate", Zone::Hand);
    announce(&mut counter, negate, &[Target::Spell(spell)]);
    settle(&mut counter);
    assert_eq!(counter.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(counter.state.players[p.index()].life, 34);

    let copier = put(&mut game, p, "See Double", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: copier });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.state.stack.last().unwrap().is_copy);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().kicker,
        Some(true)
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 34);
    cast_shock(&mut game, p, true);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 38);
    assert_eq!(
        game.state.players[p.other().index()]
            .turn_facts
            .kicked_casts,
        0
    );
}

#[test]
fn printed_kicker_filters_the_private_look_and_public_graveyard_independently_of_casts() {
    let p = Player::P0;
    let look = Card::from_name("Opt").unwrap();
    let recover = Card::from_name("Negate").unwrap();
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &CHOICES),
        (look, &LOOK),
        (recover, &RECOVER),
        (observer, &OBSERVER),
    ]);
    let mut game = scenario(p);
    let found = spawn(&mut game, p, Card::Shock, Zone::Library);
    let decoy = spawn(&mut game, p, observer, Zone::Library);
    let last = spawn(&mut game, p, Card::Forest, Zone::Library);
    let spell = spawn(&mut game, p, look, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(
        game.observe(p).library_selection.unwrap().candidates,
        vec![game.object_ref(found)]
    );
    assert!(game.observe(p.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: decoy });
    reject(&mut game, Action::SelectLibrary { card: last });
    act(&mut game, Action::SelectLibrary { card: found });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(found).zone, Zone::Hand);
    let paid = cast_shock(&mut game, p, false);
    settle(&mut game);
    let other = spawn(&mut game, p, observer, Zone::Graveyard);
    let spell = spawn(&mut game, p, recover, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(paid),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(paid).zone, Zone::Hand);
}

#[test]
fn kicked_only_mana_funds_an_entire_kicked_spell_in_both_payment_worlds() {
    let p = Player::P0;
    let producer = Card::from_name("Short Bow").unwrap();
    let instant = Card::from_name("Think Twice").unwrap();
    let _rules = fixture_rules::activate(&[(instant, &CHOICES), (producer, &MANA)]);
    let mut root = scenario(p);
    let source = spawn(&mut root, p, producer, Zone::Battlefield);
    let card = spawn(&mut root, p, instant, Zone::Hand);
    let opt = put(&mut root, p, "Opt", Zone::Hand);
    root.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    let colored = Action::ActivateMana {
        card: source,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 2, 0, 0, 0, 0],
    };
    let mut floated = root.clone();
    act(&mut floated, colored.clone());
    assert!(
        floated
            .observe(p)
            .mana_lots
            .iter()
            .any(|lot| lot.restriction == ManaRestrictionView::KickedSpell)
    );
    for (mut game, preloaded) in [(root, false), (floated, true)] {
        reject(&mut game, Action::AnnounceCast { card: opt });
        act(&mut game, Action::AnnounceCast { card });
        reject(&mut game, Action::ChooseKicker { pay: false });
        let saved = game.snapshot();
        let action = Action::ChooseKicker { pay: true };
        let index = game
            .legal_actions()
            .iter()
            .position(|entry| *entry == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        if !preloaded {
            act(&mut game, colored.clone());
        }
        pay(&mut game);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
        assert_eq!(game.state.players[p.index()].turn_facts.kicked_casts, 1);
    }
}
