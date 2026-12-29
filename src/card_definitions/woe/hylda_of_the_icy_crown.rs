// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::OpponentCreatureTappedByYou { one_or_more: false },
            &[
                Instruction::MayPayMana {
                    cost: generic(1),
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::modal(&[
                SpellMode::untargeted(
                    "Create a 4/4 white and blue Elemental creature token.",
                    &[Instruction::create_tokens(Card(5547), 1)],
                ),
                SpellMode::untargeted(
                    "Put a +1/+1 counter on each creature you control.",
                    &[Instruction::put_group_counters(
                        BattlefieldGroup::YOUR_CREATURES,
                        CounterKind::PlusOne,
                        1,
                    )],
                ),
                SpellMode::untargeted(
                    "Scry 2, then draw a card.",
                    &[Instruction::scry(2), Instruction::draw(1)],
                ),
            ])],
        ),
    ],
    ..CardRules::EMPTY
};
