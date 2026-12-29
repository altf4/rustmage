pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::ChooseGrantKeywords {
            subject: Subject::Targets,
            choices: &[
                Keywords::PROTECTION_WHITE,
                Keywords::PROTECTION_BLUE,
                Keywords::PROTECTION_BLACK,
                Keywords::PROTECTION_RED,
                Keywords::PROTECTION_GREEN,
            ],
        }],
    }],
    activated: &[ActivatedAbility::TAP_WHITE],
    ..CardRules::EMPTY
};
