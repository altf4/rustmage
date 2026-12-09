pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::CANT_BLOCK,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 0,
            other: true,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::PhyrexianActivationCost(ChoiceColor::White),
            Instruction::ChooseColor,
            Instruction::GrantToxic {
                subject: Subject::Targets,
                amount: 1,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::GrantChosenColorHexproof(Subject::Targets),
            Instruction::CannotBeBlockedByChosenColor(Subject::Targets),
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        toxic: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
