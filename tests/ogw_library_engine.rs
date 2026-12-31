//! Public library decisions, copied characteristics and exact entry fallback.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const DEPLOY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RevealTopMayDeployPermanent { maximum: 3 }],
    ),
    ..CardRules::EMPTY
};

const COPY: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO,
        &[
            Instruction::RevealTopIfCreature { skip: 2 },
            Instruction::may(1),
            Instruction::CopyRevealedTopToOtherCreaturesUntilEnd,
            Instruction::MayBottomRevealedTop,
        ],
    )],
    ..CardRules::EMPTY
};

#[test]
fn exact_public_top_can_enter_or_reach_a_known_hand_without_a_draw() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &DEPLOY)]);
    for (name, eligible) in [
        ("Grizzly Bears", true),
        ("Forest", true),
        ("Vampire Nighthawk", true),
        ("Hill Giant", false),
        ("Shock", false),
        ("Knight's Pledge", false),
    ] {
        let p = Player::P1;
        let mut g = scenario(p);
        let top = put(&mut g, p, name, Zone::Library);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        for viewer in [p, p.other()] {
            let view = g.observe(viewer);
            assert_eq!(
                view.last_library_reveal.unwrap().revealed.card,
                Card::from_name(name).unwrap()
            );
            assert_eq!(view.library_selection.is_some(), eligible, "{name}");
        }
        if eligible {
            let mut accepted = g.clone();
            act(&mut accepted, Action::SelectLibrary { card: top });
            act(&mut accepted, Action::FinishLibrarySelection);
            assert_eq!(accepted.object_view(top).zone, Zone::Battlefield, "{name}");
            assert!(!accepted.object_view(top).tapped);
            act(&mut g, Action::FinishLibrarySelection);
        }
        assert_eq!(g.object_view(top).zone, Zone::Hand, "{name}");
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
        assert!(g.observe(p.other()).known_hand.contains(&g.object_ref(top)));
    }
}

#[test]
fn revealed_creature_copy_and_bottom_choices_are_independent_and_do_not_trigger_entry() {
    let card = Card::from_name("Hill Giant").unwrap();
    let _scope = fixture_rules::activate(&[(card, &COPY)]);
    let p = Player::P0;
    for name in ["Elvish Visionary", "Island"] {
        let mut g = scenario(p);
        let source = spawn(&mut g, p, card, Zone::Battlefield);
        let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let top = put(&mut g, p, name, Zone::Library);
        let initial = g.object_ref(top);
        act(
            &mut g,
            Action::Activate {
                card: source,
                ability: 0,
                target: None,
                payment: [0; 6],
                counter_payment: Counters::default(),
            },
        );
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        let creature = name == "Elvish Visionary";
        assert_eq!(
            g.observe(p.other()).known_library_top[p.index()]
                .unwrap()
                .card,
            Card::from_name(name).unwrap()
        );
        for copy in [true, false] {
            let mut branch = g.clone();
            if creature {
                act(&mut branch, Action::ChooseOptional { accept: copy });
            }
            let expected = if copy && creature { (1, 1) } else { (2, 2) };
            assert_eq!(stats(&branch, other), expected);
            assert_eq!(stats(&branch, source), (2, 3));
            assert_eq!(stats(&branch, enemy), (2, 2));
            let mut keep = branch.clone();
            act(&mut keep, Action::FinishLibrarySelection);
            assert_eq!(
                keep.state.players[p.index()].library.last().copied(),
                Some(top)
            );
            assert_eq!(keep.object_ref(top), initial);
            act(&mut branch, Action::OrderLibraryBottom { card: top });
            assert_eq!(branch.state.players[p.index()].library.first(), Some(&top));
            assert_eq!(branch.state.players[p.index()].cards_drawn_this_turn, 0);
            assert!(branch.state.stack.is_empty());
            assert_eq!(stats(&branch, other), expected);
            branch.finish_cleanup();
            assert_eq!(stats(&branch, other), (2, 2));
        }
    }
}

#[test]
fn public_deployment_uses_entry_prohibitions_and_nontargeted_aura_hosts() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &DEPLOY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let cage = put(&mut g, p.other(), "Grafdigger's Cage", Zone::Battlefield);
    let host = put(&mut g, p.other(), "Vine Mare", Zone::Battlefield);
    let creature = put(&mut g, p, "Bear Cub", Zone::Library);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Hand);
    assert!(
        g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(creature))
    );
    let aura = put(&mut g, p, "Knight's Pledge", Zone::Library);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::SelectLibrary { card: aura });
    act(&mut g, Action::FinishLibrarySelection);
    let object = g.object_ref(cage);
    reject(&mut g, Action::ChooseAuraAttachment { object });
    let object = g.object_ref(host);
    crate::iko::branch(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Battlefield);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
    assert_eq!(stats(&g, host), (7, 5));
}
