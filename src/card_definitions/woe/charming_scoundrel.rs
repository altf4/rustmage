pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Discard a card, then draw a card.",
                targets: TargetPlan::NONE,
                program: &[Instruction::discard(1), Instruction::draw(1)],
            },
            SpellMode {
                text: "Create a Treasure token.",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card(5302), 1)],
            },
            SpellMode {
                text: "Create a Wicked Role token attached to target creature you control.",
                targets: one(TargetRule::YOUR_CREATURE),
                program: &[Instruction::CreateRole {
                    token: Card(5248),
                    subject: Subject::Targets,
                }],
            },
        ])],
    }],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
