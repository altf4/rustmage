use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::MayDiscardOneNonlandReflexive(0),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[Instruction::Damage(3)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn filtered_single_discard_cannot_discard_land_and_queues_only_an_actual_discard() {
    let spell_card = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell_card, &DISCARD)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let land = put(&mut game, p, "Forest", Zone::Hand);
        let nonland = put(&mut game, p, "Opt", Zone::Library);
        let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, p, "Opt", Zone::Hand);
        let mut only_lands = game.clone();
        only_lands.state.objects[nonland as usize].card = Card::Forest;
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.observe(p).hand_choice.is_some());
        assert!(game.observe(p.other()).hand_choice.is_none());
        assert_eq!(game.object_view(nonland).zone, Zone::Hand);

        cast(&mut only_lands, spell, None);
        act(&mut only_lands, Action::Pass);
        act(&mut only_lands, Action::Pass);
        assert_eq!(
            serde_json::to_value(only_lands.observe(p.other())).unwrap(),
            serde_json::to_value(game.observe(p.other())).unwrap(),
        );
        assert!(only_lands.observe(p).hand_choice.is_some());
        assert_eq!(
            only_lands
                .legal_actions()
                .into_iter()
                .filter(|action| !matches!(action, Action::Concede))
                .collect::<Vec<_>>(),
            [Action::ChooseHandCard { object: None }],
        );
        act(&mut only_lands, Action::ChooseHandCard { object: None });
        settle(&mut only_lands);
        assert_eq!(only_lands.object_view(victim).zone, Zone::Battlefield);
        assert_eq!(only_lands.object_view(nonland).zone, Zone::Hand);

        let object = game.object_ref(land);
        reject(
            &mut game,
            Action::ChooseHandCard {
                object: Some(object),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );

        let snapshot = game.snapshot();
        let choose = Action::ChooseHandCard {
            object: Some(game.object_ref(nonland)),
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choose)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, game.revision(), index).unwrap();
        act(&mut game, choose);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.object_view(nonland).zone, Zone::Graveyard);
        assert_eq!(game.object_view(land).zone, Zone::Hand);
        assert_eq!(game.object_view(victim).zone, Zone::Battlefield);

        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);

        indexed.restore(&snapshot).unwrap();
        act(&mut indexed, Action::ChooseHandCard { object: None });
        settle(&mut indexed);
        assert_eq!(indexed.object_view(nonland).zone, Zone::Hand);
        assert_eq!(indexed.object_view(victim).zone, Zone::Battlefield);
    }
}
