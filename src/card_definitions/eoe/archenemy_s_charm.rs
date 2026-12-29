// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Exile target creature or planeswalker.",
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[Instruction::EXILE],
        },
        SpellMode {
            text: "Return one or two target creature and/or planeswalker cards from your graveyard to your hand.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::in_your_graveyard(1 | PLANESWALKER_KIND),
                min: 1,
                max: 2,
            }),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Put two +1/+1 counters on target creature you control. It gains lifelink until end of turn.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::LIFELINK,
                },
            ],
        },
    ]),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
