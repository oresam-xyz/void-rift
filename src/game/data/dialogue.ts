export interface DialogueChoice {
  label: string
  faction: 'dominion' | 'collective' | 'silence' | 'neutral'
  repChange: number
  nextText: string
}

export interface DialogueData {
  id: string
  speaker: string
  speakerColor: string
  text: string
  choices: DialogueChoice[]
}

export const DIALOGUES: Record<string, DialogueData> = {
  act1_choice1: {
    id: 'act1_choice1',
    speaker: 'COLLECTIVE MINER — Kael',
    speakerColor: '#00ced1',
    text: '"Our drill ship is venting atmo. Dominion picked us clean before you showed up. We just need a window to jump. You going to give us that, or walk away like the rest?"',
    choices: [
      {
        label: 'Cover their escape.',
        faction: 'collective',
        repChange: 15,
        nextText: '"We\'ll remember this. The Collective doesn\'t forget debts."',
      },
      {
        label: 'Not your problem.',
        faction: 'dominion',
        repChange: 5,
        nextText: '"Figured. Another mercenary. Good luck when the Silence comes for you too."',
      },
      {
        label: 'Demand payment first.',
        faction: 'neutral',
        repChange: 0,
        nextText: '"Fine. 30 scrap. You earn it."',
      },
    ],
  },
  act1_boss_aftermath: {
    id: 'act1_boss_aftermath',
    speaker: 'DOMINION ENVOY — Commander Veth',
    speakerColor: '#ffd700',
    text: '"Impressive work. The Omen was a symbol — now it\'s debris. The Dominion has uses for pilots with your... discretion. Join us, or get out of our space."',
    choices: [
      {
        label: 'Accept the Dominion\'s offer.',
        faction: 'dominion',
        repChange: 20,
        nextText: '"Wise. Report to sector command. You\'ll be compensated."',
      },
      {
        label: 'Refuse. Work alone.',
        faction: 'neutral',
        repChange: 0,
        nextText: '"Neutrality is a luxury that won\'t last. Remember I gave you the choice."',
      },
    ],
  },
  act1_anomaly: {
    id: 'act1_anomaly',
    speaker: 'UNKNOWN SIGNAL',
    speakerColor: '#8a2be2',
    text: '"...you found the marker. You are... unexpected. The conflict you fight in is a footnote. What we watch is older. Stay aware, pilot."',
    choices: [
      {
        label: 'Acknowledge the signal.',
        faction: 'silence',
        repChange: 10,
        nextText: '"Good. We will speak again."',
      },
      {
        label: 'Cut the channel.',
        faction: 'neutral',
        repChange: 0,
        nextText: 'Static. Then silence.',
      },
    ],
  },
}
