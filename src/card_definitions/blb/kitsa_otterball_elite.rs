const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::PROWESS],
    activated: &[
        ActivatedAbility {
            program: &[Instruction::draw(1), Instruction::discard(1)],
            ..TAP
        },
        ActivatedAbility {
            guard: ActivationGuard::SourcePowerAtLeast(3),
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..TAP.cost
            },
            targets: one(TargetRule::your_spell(INSTANT_OR_SORCERY)),
            program: &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
