// Directly authored from the paired Oracle and pinned XMage sources.
const GRIMOIRE_RULES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::NoMaximumHandSize,
        StaticAbilityFragment::CantLoseFromNonpositiveLife,
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersIfCastByController,
            &[Instruction::draw(5)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::LifeEventAmount,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LifeLost {
                relation: CastRelation::You,
            },
            &[
                Instruction::discard_from(PlayerSet::Controller, AmountValue::LifeEventAmount),
                Instruction::If {
                    guard: StepGuard::at_most(StatValue::ControllerHandSize, 0),
                    skip: 1,
                },
                Instruction::LoseGame(PlayerSet::Controller),
            ],
        ),
    ],
    static_groups: GRIMOIRE_RULES,
    ..CardRules::EMPTY
};
