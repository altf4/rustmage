pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::PROWESS],
    activated: &[
        ActivatedAbility::tap(&[Instruction::draw(1), Instruction::discard(1)]),
        ActivatedAbility {
            guard: ActivationGuard::SourcePowerAtLeast(3),
            ..ActivatedAbility::battlefield(
                ActivationCost::mana_and_tap(generic(2)),
                one(TargetRule::your_spell(INSTANT_OR_SORCERY)),
                &[Instruction::CopyTargetSpell {
                    group: 0,
                    retarget: true,
                    exceptions: CopyExceptions::NONE,
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
