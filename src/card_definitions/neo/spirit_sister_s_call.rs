use rustmage_core::engine::SelfGrantedAbilityKind;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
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
