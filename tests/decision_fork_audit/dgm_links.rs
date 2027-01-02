use super::*;

const BEARER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE.union(Keywords::DOUBLE_STRIKE),
    ..CardRules::EMPTY
};
const CIPHER: CardRules = CardRules {
    triggers: &[TriggeredAbility::CIPHER],
    ..spell(&[Instruction::draw(1), Instruction::Cipher { ability: 0 }])
};

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Grizzly Bears", "Opt"])
            .rules("Grizzly Bears", &BEARER)
            .rules("Opt", &CIPHER)
            .start(audit);
        let card = t.id("Grizzly Bears");
        let spell = t.id("Opt");
        t.resolve("Grizzly Bears");
        t.resolve("Opt");
        assert_eq!(t.kind(), K::EffectChoice);
        let object = t.game().object_ref(card);
        t.reject(Action::ChooseEffectObject {
            object: t.game().object_ref(spell),
        });
        t.act(Action::ChooseEffectObject { object });
        let original = t.game().object_ref(spell);
        t.until(K::Attackers);
        t.act(Action::Attack { card });
        t.act(Action::FinishAttackers);
        t.until(K::Blockers);
        t.act(Action::FinishBlockers);
        let mut declined = None;
        for step in [Step::FirstStrikeDamage, Step::CombatDamage] {
            t.pass();
            assert_eq!(t.game().state.step, step);
            let trigger = t.game().state.stack.last().unwrap();
            assert_eq!(trigger.source.unwrap().object, object);
            assert_eq!(
                trigger.attachment_trigger.as_ref().unwrap().grantor,
                original
            );
            t.pass();
            assert_eq!(t.kind(), K::ResolutionCasts);
            let copy = t
                .game()
                .observe(P1)
                .resolution_free_casts
                .unwrap()
                .remaining[0];
            let cast = |object| Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            };
            t.reject(cast(original));
            if let Some(previous) = declined {
                t.reject(cast(previous));
                t.act(cast(copy));
                t.finish_payment();
                assert_eq!(t.kind(), K::Priority);
                t.pass();
            } else {
                declined = Some(copy);
                t.act(Action::FinishResolutionCasts);
            }
            assert_eq!(t.kind(), K::Priority);
            assert_eq!(t.game().object_view(copy.card).zone, Zone::Outside);
            assert_eq!(t.game().object_ref(spell), original);
            assert_eq!(t.game().observe(P1).temporary_abilities.len(), 1);
        }
        assert_eq!(t.game().state.players[P0.index()].cards_drawn_this_turn, 2);
    }
    {
        const GRANT: CardRules = CardRules {
            effect: Effect::Creature(2, 7),
            triggers: &[TriggeredAbility::EXTORT, TriggeredAbility::GRANTED_EXTORT],
            static_groups: &[StaticAbilityGroup {
                line: 1,
                first_layer: AbilityLayer::Ability,
                fragments: &[StaticAbilityFragment::ControlledCreatureTrigger {
                    ability: 1,
                    other: true,
                    nontoken: false,
                }],
            }],
            ..CardRules::EMPTY
        };
        let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Ornithopter"])
            .rules("Grizzly Bears", &GRANT)
            .start(audit);
        t.resolve("Bear Cub");
        t.resolve("Grizzly Bears");
        t.cast("Ornithopter", None);
        t.first(K::OrderTriggers);
        t.pass();
        assert_eq!(t.kind(), K::ResolutionMana);
        t.act(Action::PayResolutionMana {
            payment: [0, 0, 1, 0, 0, 0],
        });
        t.pass();
        t.act(Action::DeclineResolutionMana);
        t.pass();
        assert_eq!(t.game().state.players[P0.index()].life, 21);
        assert_eq!(t.game().state.players[P1.index()].life, 19);
    }
    {
        const CALLBACK: CardRules = CardRules {
            triggers: &[TriggeredAbility::untargeted(
                TriggerCondition::DelayedTargetEvent,
                &[Instruction::may(1), Instruction::draw(1)],
            )],
            ..spell(&[
                Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::AnyCreatureEntry,
                    ability: 0,
                    once: false,
                },
                Instruction::CreateTokens {
                    players: PlayerSet::Opponent,
                    token: Card::SosPestToken,
                    amount: AmountValue::Fixed(2),
                    tapped: false,
                },
            ])
        };
        let mut t = Deal::new(&["Opt"]).rules("Opt", &CALLBACK).start(audit);
        t.resolve("Opt");
        t.first(K::OrderTriggers);
        for accept in [false, true] {
            t.pass();
            assert_eq!(t.kind(), K::EffectOptional);
            assert_eq!(t.game().actor(), Some(P0));
            t.act(Action::ChooseOptional { accept });
        }
        assert_eq!(t.game().state.players[P0.index()].cards_drawn_this_turn, 1);
    }
}
