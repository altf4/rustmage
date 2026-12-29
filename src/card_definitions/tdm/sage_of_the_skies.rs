// Source-audited direct typed definition; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfCast,
            guard: StepGuard::at_least(StatValue::SpellsCastThisTurn, 2),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCapturedSpell {
            count: SpellCopyCount::Fixed(1),
            retarget: false,
            modification: CapturedSpellModification::None,
        }],
    }],
    ..CardRules::EMPTY
};
