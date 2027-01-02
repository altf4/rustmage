use super::*;

const RETURN: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Red, ChoiceColor::White],
            ))
        },
        &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::ExileAndRemember,
            ),
            Instruction::ScheduleStepWithExiledResult {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[
            Instruction::ReturnDelayedExiledPermanentsToOwnersRemember,
            Instruction::GrantRememberedCreatures(Keywords::HASTE),
        ],
    )],
    ..CardRules::EMPTY
};
const UNLEASH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Unleash],
    }],
    ..CardRules::EMPTY
};

const DAMAGE: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfDies),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
        program: &[Instruction::damage(2)],
    }],
    ..spell(&[Instruction::affect_group(
        BattlefieldGroup::YOUR_CREATURES,
        BattlefieldGroupEffect::grant_trigger(0),
    )])
};

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Glorious Anthem", "Grizzly Bears", "Bear Cub"])
            .rules("Glorious Anthem", &RETURN)
            .rules("Grizzly Bears", &UNLEASH)
            .start(audit);
        t.resolve("Glorious Anthem");
        t.resolve("Grizzly Bears");
        t.act(Action::ChooseEntryUnleash { counter: false });
        t.resolve("Bear Cub");
        let anthem = t.id("Glorious Anthem");
        let bear = t.id("Grizzly Bears");
        let cub = t.id("Bear Cub");
        t.announce_ability("Glorious Anthem", 0);
        t.finish_payment();
        assert_eq!(t.game().object_view(anthem).zone, Zone::Exile);
        assert!(t.game().on_battlefield(bear));
        t.pass();
        let exile = [bear, cub].map(|card| t.game().object_ref(card));
        t.until(K::EntryUnleash);
        assert_eq!(t.game().state.step, Step::BeginCombat);
        for player in [P0, P1] {
            assert_eq!(
                t.game().observe(player).entry_unleash.unwrap().entrant,
                Some(exile[0])
            );
        }
        for object in exile {
            assert_eq!(t.game().object_view(object.card).zone, Zone::Exile);
        }
        t.reject(Action::Pass);
        t.act(Action::ChooseEntryUnleash { counter: true });
        assert_eq!(t.game().counter_count(bear, CounterKind::PlusOne), 1);
        t.until(K::Attackers);
        for object in exile {
            let card = object.card;
            assert_ne!(t.game().object_ref(card), object);
            assert!(t.game().keywords(card).contains(Keywords::HASTE));
            t.act(Action::Attack { card });
        }
        t.act(Action::FinishAttackers);
    }
    {
        const ALLY: CardRules = opener(2, 2);
        const ENEMY: CardRules = opener(3, 4);
        let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Opt", "Shock"])
            .other(&["Hill Giant", "Aegis Turtle"])
            .rules("Grizzly Bears", &ALLY)
            .rules("Bear Cub", &ALLY)
            .rules("Hill Giant", &ENEMY)
            .rules("Aegis Turtle", &ENEMY)
            .rules("Opt", &DAMAGE)
            .start(audit);
        let dying = t.game().object_ref(t.id("Grizzly Bears"));
        let enemy = t.id("Hill Giant");
        t.resolve("Opt");
        assert_eq!(t.game().observe(P1).temporary_abilities.len(), 2);
        t.cast("Shock", Some(Target::Card(dying.card)));
        t.pass();
        assert_eq!(t.kind(), K::Targets);
        t.reject(Action::ChooseTarget {
            target: t.target("Bear Cub"),
        });
        t.target_card("Hill Giant");
        assert_eq!(t.game().state.stack[0].source.unwrap().object, dying);
        t.pass();
        assert_eq!(t.game().object_view(enemy).damage, 2);
        assert_eq!(t.game().observe(P1).temporary_abilities.len(), 1);
    }
}
