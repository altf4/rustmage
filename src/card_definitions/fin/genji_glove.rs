// The combat packet identifies the original attacker even if the Glove moves.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(
            Keywords::DOUBLE_STRIKE,
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::FirstCombatPhase,
            event: &TriggerCondition::EquippedAttacks,
        },
        &[
            Instruction::Untap(Subject::Attached),
            Instruction::AdditionalCombat,
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
