const fn grant(colored: Mana, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    activated: &[
        grant(
            [1, 0, 0, 0, 0, 0],
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::VIGILANCE,
            }],
        ),
        grant(
            [0, 0, 1, 0, 0, 0],
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::DEATHTOUCH,
            }],
        ),
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5477), 2)],
    }],
    ..CardRules::EMPTY
};
