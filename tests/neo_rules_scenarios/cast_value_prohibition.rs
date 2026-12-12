use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LOCK: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ProhibitOpponentCastEventManaValueUntilNextTurn],
    }],
    ..CardRules::EMPTY
};
const EMPTY: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    ..CardRules::EMPTY
};
const VARIABLE: CardRules = CardRules {
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..EMPTY
};
const RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Graveyard,
                    relation: 0,
                    kind: 16,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: true,
                })),
                minimum: 1,
                skip: 2,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnGraveyardToHandMatching(SearchFilter::Artifact),
                players: PlayerSet::Controller,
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
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn graveyard_artifact_return_is_mandatory_and_only_an_empty_selection_draws() {
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::Divination, &RECOVER)]);
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let foreign = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Graveyard);
    let wrong = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let mut empty = g.clone();
    cast(&mut empty, spell, None);
    settle(&mut empty);
    assert_eq!(empty.hand_count(p), 1);
    let boot = put(&mut g, p, "Swiftfoot Boots", Zone::Graveyard);
    put(&mut g, p, "Gingerbrute", Zone::Graveyard);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::ChooseOptional { accept: false });
    for id in [foreign, wrong] {
        let object = g.object_ref(id);
        reject(&mut g, Action::SelectGraveyardReturn { object });
    }
    let object = g.object_ref(boot);
    act(&mut g, Action::SelectGraveyardReturn { object });
    settle(&mut g);
    assert_eq!(g.object_view(boot).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
}
fn cast_x(g: &mut Game, card: CardId, x: u32) {
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseX { value: x });
    pay(g);
}
#[test]
fn captured_cast_values_keep_separate_x_holes_until_the_controllers_next_turn() {
    let p = Player::P0;
    let rival = p.other();
    let variable = Card::from_name("Torch the Witness").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LOCK),
        (variable, &VARIABLE),
        (Card::Divination, &EMPTY),
    ]);
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let one = spawn(&mut g, p, variable, Zone::Hand);
    let two = spawn(&mut g, p, variable, Zone::Hand);
    let value = variable.fixed_mana_value();
    cast_x(&mut g, one, 0);
    settle(&mut g);
    cast_x(&mut g, two, 2);
    g.move_object(source, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.prohibited_cast_values(rival), [value, value + 2]);
    assert!(g.prohibited_cast_values(p).is_empty());
    g.state.step = Step::End;
    for _ in 0..8 {
        if g.state.active == rival {
            break;
        }
        act(&mut g, Action::Pass);
    }
    assert_eq!(g.prohibited_cast_values(rival), [value, value + 2]);
    g.state.step = Step::Main1;
    g.state.priority = rival;
    g.state.pending = Pending::Priority;
    g.state.players[rival.index()].mana = [5; 6];
    let fixed = put(&mut g, rival, "Divination", Zone::Hand);
    assert_eq!(Card::Divination.fixed_mana_value(), value + 2);
    reject(&mut g, Action::AnnounceCast { card: fixed });
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a,Action::Cast{card,..} if *card==fixed))
    );
    let theirs = spawn(&mut g, rival, variable, Zone::Hand);
    let mut expires = g.clone();
    act(&mut g, Action::AnnounceCast { card: theirs });
    for x in [0, 2] {
        reject(&mut g, Action::ChooseX { value: x });
    }
    let domain = g.x_choice().unwrap();
    assert!(domain.contains(1) && domain.contains(3));
    let saved = g.snapshot();
    let mut indexed = g.clone();
    let action = Action::ChooseX { value: 1 };
    let i = g.legal_actions().iter().position(|a| *a == action).unwrap();
    indexed.apply_index(rival, g.revision(), i).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::ChooseX { value: 3 });
    expires.state.step = Step::End;
    for _ in 0..8 {
        if expires.state.active == p {
            break;
        }
        act(&mut expires, Action::Pass);
    }
    assert!(expires.prohibited_cast_values(rival).is_empty());
}
