pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledKeywordCreatureBecomesBlocked(Keywords::MENACE),
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::SacrificeBlockingEventAttacker,
            players: PlayerSet::EventPlayer,
            filter: SacrificeFilter::CREATURE,
            amount: AmountValue::Fixed(1),
            optional_skip: None,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 1, 1, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                keyword: Keywords::MENACE,
                ..CreatureFilter::YOURS
            }]),
            1,
            0,
        )],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
