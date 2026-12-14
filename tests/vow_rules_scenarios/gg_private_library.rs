use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LOOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::MayPutHandLand {
                tapped: true,
                skip: 1,
            },
            Instruction::DrawAndRepeatHandLand,
        ],
    ),
    ..CardRules::EMPTY
};
const LANDFALL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn private_land_choices_include_the_fresh_draw_and_keep_landfall_waiting_until_the_loop_finishes() {
    let p = Player::P0;
    let _r = fixture_rules::activate(&[(Card::Shock, &LOOP), (Card::HillGiant, &LANDFALL)]);
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let first = put(&mut g, p, "Island", Zone::Hand);
    let leave = put(&mut g, p, "Forest", Zone::Hand);
    let second = put(&mut g, p, "Mountain", Zone::Library);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let life = g.state.players[p.index()].life;
    cast(&mut g, spell, None);
    passes(&mut g);
    let reference = g.object_ref(first);
    act(&mut g, Action::PutHandLand { object: reference });
    assert!(g.object_view(first).tapped);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].life, life);
    assert!(g.state.stack.is_empty());
    let saved = g.snapshot();
    let second_action = Action::PutHandLand {
        object: g.object_ref(second),
    };
    let mut indexed = g.clone();
    let i = g
        .legal_actions()
        .iter()
        .position(|a| a == &second_action)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(&mut g, second_action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert!(g.object_view(second).tapped);
    assert_eq!(g.state.players[p.index()].life, life);
    assert_eq!(g.object_view(leave).zone, Zone::Hand);
    act(&mut g, Action::DeclineHandEntry);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, life + 2);
    assert!(
        g.legal_actions()
            .contains(&Action::PlayLand { card: leave })
    );
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::DeclineHandEntry);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(second).zone, Zone::Hand);
    assert_eq!(indexed.state.players[p.index()].life, life + 1);

    let mut none = scenario(p);
    put(&mut none, p, "Bear Cub", Zone::Hand);
    let spell = put(&mut none, p, "Shock", Zone::Hand);
    cast(&mut none, spell, None);
    passes(&mut none);
    assert!(matches!(none.state.pending,Pending::EffectChoice{player} if player==p));
    assert!(none.legal_actions().contains(&Action::DeclineHandEntry));
}
const REVEAL: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LookAtLibraryTops(PlayerSet::Controller),
            Instruction::MayIfLibraryNotEmpty { skip: 1 },
            Instruction::RevealTopTransformSourceIf(LibrarySelectionFilter::AllOf(&[
                LibrarySelectionFilter::Kinds(1),
                LibrarySelectionFilter::ManaValueAtLeast(6),
            ])),
        ],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn reveal_in_place_is_optional_and_public_even_when_the_card_cannot_transform_the_source() {
    let front = Card::from_name("Brigid, Clachan's Heart").unwrap();
    let _r = fixture_rules::activate(&[(front, &REVEAL)]);
    let p = Player::P0;
    for (name, transforms) in [
        ("Shivan Dragon", true),
        ("Serra Angel", false),
        ("Mountain", false),
    ] {
        let mut g = scenario(p);
        let top = put(&mut g, p, name, Zone::Library);
        let source = spawn(&mut g, p, front, Zone::Hand);
        cast(&mut g, source, None);
        passes(&mut g);
        passes(&mut g);
        let reference = g.object_ref(top);
        assert_eq!(
            g.observe(p).known_library_top[p.index()].unwrap().object,
            reference
        );
        assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
        let saved = g.snapshot();
        let yes = Action::ChooseOptional { accept: true };
        let i = g.legal_actions().iter().position(|a| a == &yes).unwrap();
        let mut indexed = g.clone();
        indexed.apply_index(p, indexed.revision(), i).unwrap();
        act(&mut g, yes);
        assert_eq!(indexed.snapshot(), g.snapshot());
        assert_eq!(
            g.object_view(source).card,
            if transforms {
                front.back_face().unwrap()
            } else {
                front
            }
        );
        let seen = g.observe(p.other()).last_library_reveal.unwrap().revealed;
        assert_eq!(
            (seen.object, seen.card),
            (RevealedLibraryCard::FACE_ONLY, g.object_view(top).card)
        );
        assert_eq!(
            g.observe(p).last_library_reveal.unwrap().revealed.object,
            reference
        );
        assert_eq!(g.object_view(top).zone, Zone::Library);
        indexed.restore(&saved).unwrap();
        act(&mut indexed, Action::ChooseOptional { accept: false });
        assert_eq!(indexed.object_view(source).card, front);
        assert!(indexed.observe(p.other()).last_library_reveal.is_none());
    }
}
