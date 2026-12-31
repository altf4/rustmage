use super::*;

const STORAGE: CardRules = CardRules {
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Storage,
                3,
            )],
        ),
        ActivatedAbility::tap(&[
            Instruction::SourceCounterCost {
                kind: CounterKind::Storage,
            },
            Instruction::AddManaScaled {
                players: PlayerSet::Controller,
                unit: ManaUnit::Combination,
                amount: AmountValue::PaidSourceCounterQuantity(CounterKind::Storage),
                quality: &ManaQuality::restricted(ManaRestriction::SubtypeSpellOrActivation(
                    "Dragon",
                )),
            },
        ]),
    ],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    let mut trial = Deal::new(&["Rogue's Passage", "Sprite Dragon"])
        .rules("Rogue's Passage", &STORAGE)
        .start(audit);
    trial.land("Rogue's Passage");
    let land = trial.id("Rogue's Passage");
    trial.activate("Rogue's Passage", 0);
    trial.pass();
    assert_eq!(trial.game().counter_count(land, CounterKind::Storage), 3);

    trial.announce("Sprite Dragon");
    trial.act(Action::AnnounceMana {
        card: land,
        ability: 1,
        counter_payment: Counters::default(),
        production: [0; 6],
    });
    assert_eq!(trial.kind(), K::SourceCounterAmount);
    assert_eq!(trial.game().source_counter_choice().unwrap().maximum, 3);
    trial.reject(Action::ChooseSourceCounterAmount { amount: 4 });
    trial.act(Action::ChooseSourceCounterAmount { amount: 2 });
    if !trial.game().object_view(land).tapped {
        trial.pay();
    }
    assert_eq!(trial.game().counter_count(land, CounterKind::Storage), 1);
    assert_eq!(trial.kind(), K::EffectMana);
    trial.reject(Action::ChooseMana {
        production: [0, 0, 0, 2, 0, 0],
    });
    trial.act(Action::ChooseMana {
        production: [0, 1, 0, 1, 0, 0],
    });
    assert_eq!(trial.kind(), K::PayCosts);
    trial.pay();
}
