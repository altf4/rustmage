use rustmage_core::engine::SelfGrantedAbilityKind;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        program: &[
            Instruction::MaySacrificeMatchingTargetCardType { skip: 3 },
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::GrantEntryResultPermanentAbility(
                SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
            ),
        ],
    }],
    ..CardRules::EMPTY
};
