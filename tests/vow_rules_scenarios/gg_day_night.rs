use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FRONT: &str = "Brigid, Clachan's Heart";
const BACK: &str = "Brigid, Doun's Mind";
const SECOND_FRONT: &str = "Ayara, Widow of the Realm";
const SECOND_BACK: &str = "Ayara, Furnace Queen";
const FRONT_RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        transforming_double_face: true,
        bound_face: Some(DayNight::Day),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BACK_RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTransforms,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    extras: &CardExtras {
        bound_face: Some(DayNight::Night),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const INTO_NIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::BecomeDayNight(DayNight::Night)],
    ),
    ..CardRules::EMPTY
};
const INTO_DAY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::BecomeDayNight(DayNight::Day)],
    ),
    ..CardRules::EMPTY
};
fn fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name(FRONT).unwrap(), &FRONT_RULES),
        (Card::from_name(BACK).unwrap(), &BACK_RULES),
        (Card::from_name(SECOND_FRONT).unwrap(), &FRONT_RULES),
        (Card::from_name(SECOND_BACK).unwrap(), &BACK_RULES),
        (Card::from_name("Opt").unwrap(), &INTO_NIGHT),
        (Card::from_name("Unsummon").unwrap(), &INTO_DAY),
        (Card::from_name("Bear Cub").unwrap(), &FRONT_RULES),
    ])
}

fn assert_designation(game: &Game, designation: Option<DayNight>) {
    for player in [Player::P0, Player::P1] {
        assert_eq!(game.observe(player).day_night, designation);
    }
}

fn spell(g: &mut Game, name: &str) -> CardId {
    let player = g.state.active;
    let card = put(g, player, name, Zone::Hand);
    cast(g, card, None);
    settle(g);
    card
}

fn cast_forked(g: &mut Game, id: CardId) {
    let actions = g.legal_actions();
    let (index, action) = actions
        .into_iter()
        .enumerate()
        .find(|(_, a)| matches!(a, Action::Cast { card, .. } if *card==id))
        .unwrap();
    let start = g.snapshot();
    let mut branch = g.clone();
    let actor = g.actor().unwrap();
    branch.apply_index(actor, branch.revision(), index).unwrap();
    act(g, action.clone());
    assert_eq!(branch.snapshot(), g.snapshot());
    let end = g.snapshot();
    g.restore(&start).unwrap();
    act(g, action);
    assert_eq!(end, g.snapshot());
}

#[test]
fn designation_is_public_and_night_entry_uses_the_back_without_transforming() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    assert_designation(&g, None);
    let first = spell(&mut g, FRONT);
    let first_ref = g.object_ref(first);
    assert_designation(&g, Some(DayNight::Day));
    assert_eq!(g.object_view(first).card, Card::from_name(FRONT).unwrap());
    assert!(!g.can_transform_permanent(first_ref));

    let night = put(&mut g, p, "Opt", Zone::Hand);
    cast_forked(&mut g, night);
    let life = g.state.players[p.index()].life;
    settle(&mut g);
    assert_designation(&g, Some(DayNight::Night));
    assert_eq!(g.object_ref(first), first_ref);
    assert_eq!(g.object_view(first).card, Card::from_name(BACK).unwrap());
    assert_eq!(g.state.players[p.index()].life, life + 1);

    let next = put(&mut g, p, SECOND_FRONT, Zone::Hand);
    cast(&mut g, next, None);
    assert_eq!(
        g.object_view(next).card,
        Card::from_name(SECOND_FRONT).unwrap()
    );
    settle(&mut g);
    assert_eq!(
        g.object_view(next).card,
        Card::from_name(SECOND_BACK).unwrap()
    );
    assert_eq!(g.transform_serial(g.object_ref(next)), 0);
    assert_eq!(g.state.players[p.index()].life, life + 1);
    spell(&mut g, "Unsummon");
    for (id, face) in [(first, FRONT), (next, SECOND_FRONT)] {
        assert_eq!(g.object_view(id).card, Card::from_name(face).unwrap());
    }
}

#[test]
fn an_untransformable_copy_establishes_day_and_previous_active_casts_set_each_untap() {
    let _rules = fixture();
    let p = Player::P0;
    let mut g = scenario(p);
    let single = spell(&mut g, "Bear Cub");
    assert_designation(&g, Some(DayNight::Day));
    let card = g.object_view(single).card;
    g.state.players[p.index()].spells_cast_this_turn = 0;
    g.state.players[p.other().index()].spells_cast_this_turn = 3;
    g.state.step = Step::End;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.state.active, p.other());
    assert_designation(&g, Some(DayNight::Night));
    assert_eq!(g.object_view(single).card, card);
    g.state.players[p.other().index()].spells_cast_this_turn = 2;
    g.state.step = Step::End;
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_designation(&g, Some(DayNight::Day));
}

#[test]
fn a_copied_spell_and_a_created_token_enter_front_face_up_before_transforming_at_night() {
    const OBSERVED_FRONT: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
        }],
        ..FRONT_RULES
    };
    const SPELL_COPIER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyCastSpell {
                prior_spells: false,
            }],
        }],
        ..CardRules::EMPTY
    };
    const CREATE_TOKEN: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            &[Instruction::CreateCopyToken {
                subject: Subject::Targets,
                amount: 1,
            }],
        ),
        ..CardRules::EMPTY
    };
    let front = Card::from_name("Blightreaper Thallid").unwrap();
    let back = Card::from_name("Blightsower Thallid").unwrap();
    let _rules = fixture_rules::activate(&[
        (front, &OBSERVED_FRONT),
        (back, &BACK_RULES),
        (Card::from_name("Ghost Vacuum").unwrap(), &SPELL_COPIER),
        (Card::from_name("Opt").unwrap(), &INTO_NIGHT),
        (Card::from_name("Unsummon").unwrap(), &CREATE_TOKEN),
    ]);
    let p = Player::P0;
    for copy_spell in [true, false] {
        let mut g = scenario(p);
        spell(&mut g, "Opt");
        let starting_life = g.state.players[p.index()].life;
        let original = if copy_spell {
            put(&mut g, p, "Ghost Vacuum", Zone::Battlefield);
            let original = spawn(&mut g, p, front, Zone::Hand);
            cast(&mut g, original, None);
            original
        } else {
            let original = spawn(&mut g, p, front, Zone::Graveyard);
            let spell = put(&mut g, p, "Unsummon", Zone::Hand);
            cast(&mut g, spell, Some(Target::Card(original)));
            original
        };
        for _ in 0..64 {
            if g.state.pending == Pending::Priority
                && g.state.stack.is_empty()
                && g.state.resolving.is_none()
                && g.state.pending_triggers.is_empty()
            {
                break;
            }
            choose(&mut g, |a| {
                matches!(
                    a,
                    Action::Pass
                        | Action::PutTrigger { .. }
                        | Action::FinishTargets
                        | Action::FinishStackTargets
                )
            });
        }
        let copies: Vec<_> = g
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.is_token() && o.zone == Zone::Battlefield && o.card == back)
            .map(|(id, _)| id as CardId)
            .collect();
        assert_eq!(copies.len(), 1);
        assert_eq!(g.transform_serial(g.object_ref(copies[0])), 1);
        assert_eq!(g.state.players[p.index()].life, starting_life + 5);
        if copy_spell {
            assert_eq!(g.object_view(original).card, back);
            assert_eq!(g.transform_serial(g.object_ref(original)), 0);
        } else {
            assert_eq!(g.object_view(original).zone, Zone::Graveyard);
        }
    }
}
