use super::*;

const STORAGE: CardRules = CardRules {
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Storage,
                6,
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
        .begin(audit);
    // Decline the helper mana source so the storage split itself must pay UR.
    trial.until(K::OpeningHand);
    trial.act(Action::FinishOpeningHand);
    trial.open();
    trial.land("Rogue's Passage");
    let land = trial.id("Rogue's Passage");
    trial.activate("Rogue's Passage", 0);
    trial.pass();
    assert_eq!(trial.game().counter_count(land, CounterKind::Storage), 6);

    trial.announce("Sprite Dragon");
    trial.act(Action::AnnounceMana {
        card: land,
        ability: 1,
        counter_payment: Counters::default(),
        production: [0; 6],
    });
    assert_eq!(trial.kind(), K::SourceCounterAmount);
    assert_eq!(trial.game().source_counter_choice().unwrap().maximum, 6);
    trial.reject(Action::ChooseSourceCounterAmount { amount: 7 });
    trial.act(Action::ChooseSourceCounterAmount { amount: 6 });
    if !trial.game().object_view(land).tapped {
        trial.pay();
    }
    assert_eq!(trial.game().counter_count(land, CounterKind::Storage), 0);
    assert_eq!(trial.kind(), K::EffectMana);
    let choice = trial.game().mana_combination_choice().unwrap();
    assert_eq!(choice.amount, 6);
    assert!(choice.guided);
    assert_eq!(trial.game().observe(P0).mana_combination, Some(choice));
    assert!(trial.game().observe(P1).mana_combination.is_none());
    assert!(trial.game().legal_action_space().manual_actions);
    let mixed = [1, 1, 1, 1, 2, 0];
    assert!(trial.game().mana_combination_production_legal(mixed));
    assert!(
        !trial
            .game()
            .mana_combination_production_legal([1, 1, 1, 0, 3, 0])
    );
    trial.raw(
        Action::ChooseMana { production: mixed },
        Action::ChooseMana {
            production: [1, 1, 1, 0, 3, 0],
        },
    );
    trial.reject(Action::ChooseMana {
        production: [0, 0, 0, 6, 0, 0],
    });
    trial.act(Action::ChooseMana {
        production: [0, 1, 0, 5, 0, 0],
    });
    assert_eq!(trial.kind(), K::PayCosts);
    trial.pay();
}
