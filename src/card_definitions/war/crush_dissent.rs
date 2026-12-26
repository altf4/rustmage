const CREATE_ARMY: Instruction = Instruction::EnsureArmy {
    player: PlayerSet::Controller,
    token: Card::from_catalogue_id(11159),
};

const fn amass(amount: AmountValue) -> Instruction {
    Instruction::Amass {
        player: PlayerSet::Controller,
        amount,
        subtype: &["Zombie"],
        remember: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[
            Instruction::CounterUnlessPay {
                cost: ManaCost {
                    colored: [0; 6],
                    generic: 2,
                },
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            },
            CREATE_ARMY,
            amass(AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
